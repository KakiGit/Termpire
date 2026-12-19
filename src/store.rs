use std::collections::HashMap;
use std::env;
use std::fmt::Write as _;
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use crate::game::{Depot, Game, Profile};

const MAGIC: &str = "TERMPIRE";
const VERSION: &str = "3";

#[derive(Debug)]
pub struct Saved {
    pub game: Game,
    pub saved_at: u64,
}

#[derive(Debug)]
pub enum LoadOutcome {
    Missing,
    Loaded(Saved),
    Corrupt {
        message: String,
        backup: Option<Saved>,
    },
}

enum ReadError {
    Missing,
    Invalid(String),
}

#[derive(Debug, Clone)]
pub struct Store {
    path: PathBuf,
}

impl Store {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn from_env() -> Self {
        Self::new(default_path())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> LoadOutcome {
        match read_saved(&self.path) {
            Ok(saved) => LoadOutcome::Loaded(saved),
            Err(ReadError::Missing) => LoadOutcome::Missing,
            Err(ReadError::Invalid(message)) => LoadOutcome::Corrupt {
                message,
                backup: read_saved(&self.with_suffix(".bak")).ok(),
            },
        }
    }

    pub fn save(&self, game: &Game, saved_at: u64) -> io::Result<()> {
        if let Some(parent) = self.path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent)?;
        }

        let temp = self.with_suffix(".tmp");
        let backup = self.with_suffix(".bak");
        write_synced(&temp, encode(game, saved_at).as_bytes())?;
        self.rotate_backup(&backup)?;
        replace_file(&temp, &self.path)
    }

    fn rotate_backup(&self, backup: &Path) -> io::Result<()> {
        let Ok(existing) = fs::read_to_string(&self.path) else {
            return Ok(());
        };
        if decode(&existing).is_err() {
            return Ok(());
        }
        fs::copy(&self.path, backup)?;
        Ok(())
    }

    fn with_suffix(&self, suffix: &str) -> PathBuf {
        let mut name = self.path.as_os_str().to_os_string();
        name.push(suffix);
        PathBuf::from(name)
    }
}

pub fn default_path() -> PathBuf {
    if let Some(path) = env::var_os("TERMPIRE_SAVE").filter(|v| !v.is_empty()) {
        return PathBuf::from(path);
    }
    let data_home = env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os("HOME")
                .filter(|v| !v.is_empty())
                .map(|home| PathBuf::from(home).join(".local").join("share"))
        })
        .unwrap_or_else(|| PathBuf::from("."));
    data_home.join("termpire").join("save.txt")
}

fn read_saved(path: &Path) -> Result<Saved, ReadError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Err(ReadError::Missing),
        Err(error) => return Err(ReadError::Invalid(format!("cannot read file: {error}"))),
    };
    decode(&text).map_err(ReadError::Invalid)
}

fn write_synced(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(not(windows))]
fn replace_file(temp: &Path, destination: &Path) -> io::Result<()> {
    fs::rename(temp, destination)
}

#[cfg(windows)]
fn replace_file(temp: &Path, destination: &Path) -> io::Result<()> {
    if destination.exists() {
        fs::remove_file(destination)?;
    }
    fs::rename(temp, destination)
}

fn encode(game: &Game, saved_at: u64) -> String {
    let mut body = String::new();
    add(&mut body, "saved_at", saved_at);
    add(&mut body, "hero_seed", game.hero_seed);
    add(&mut body, "rng_state", game.rng.state);
    add(&mut body, "runs", game.runs());
    add(&mut body, "victories", game.victories());
    add(&mut body, "profile", game.profile().encode());
    add(&mut body, "depot", game.depot.encode());
    let sum = checksum(body.as_bytes());
    format!("{MAGIC} {VERSION} {sum:016x}\n{body}")
}

fn decode(text: &str) -> Result<Saved, String> {
    let (header, body) = text
        .split_once('\n')
        .ok_or_else(|| "missing header".to_string())?;
    verify_header(header, body)?;
    let fields = parse_fields(body)?;
    build_saved(&fields)
}

fn verify_header(header: &str, body: &str) -> Result<(), String> {
    let mut parts = header.split_whitespace();
    match parts.next() {
        Some(MAGIC) => {}
        _ => return Err("not a Termpire save".to_string()),
    }
    match parts.next() {
        Some("1") | Some("2") | Some("3") => {}
        Some(other) => return Err(format!("unsupported save version: {other}")),
        None => return Err("missing save version".to_string()),
    }
    let sum_text = parts.next().ok_or_else(|| "missing checksum".to_string())?;
    if parts.next().is_some() {
        return Err("malformed header".to_string());
    }
    let expected = u64::from_str_radix(sum_text, 16).map_err(|_| "invalid checksum".to_string())?;
    if checksum(body.as_bytes()) != expected {
        return Err("checksum mismatch".to_string());
    }
    Ok(())
}

fn parse_fields(body: &str) -> Result<HashMap<&str, &str>, String> {
    let mut fields = HashMap::new();
    for line in body.lines().filter(|line| !line.is_empty()) {
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| "malformed field".to_string())?;
        if key.is_empty() {
            return Err("empty field name".to_string());
        }
        if fields.insert(key, value).is_some() {
            return Err(format!("duplicate field: {key}"));
        }
    }
    Ok(fields)
}

fn build_saved(fields: &HashMap<&str, &str>) -> Result<Saved, String> {
    macro_rules! get {
        ($key:literal) => {
            fields
                .get($key)
                .copied()
                .ok_or_else(|| format!("missing field: {}", $key))?
        };
    }
    let hero_seed = parse_u64(get!("hero_seed"), "hero_seed")?;
    let rng_state = parse_u64(get!("rng_state"), "rng_state")?;
    let runs = parse_u32(get!("runs"), "runs")?;
    let victories = parse_u32(get!("victories"), "victories")?;
    let mut profile = match fields.get("profile") {
        Some(text) => Profile::decode(text)?,
        None => Profile::from_legacy(runs, victories),
    };
    if profile.runs != runs || profile.victories != victories {
        profile.runs = runs;
        profile.victories = victories;
    }
    let depot = Depot::decode(get!("depot"))?;
    let mut game = Game::restore(hero_seed, rng_state, depot, profile);
    game.sanitize();
    Ok(Saved {
        game,
        saved_at: parse_u64(get!("saved_at"), "saved_at")?,
    })
}

fn parse_u32(text: &str, key: &str) -> Result<u32, String> {
    text.parse().map_err(|_| format!("invalid integer: {key}"))
}

fn parse_u64(text: &str, key: &str) -> Result<u64, String> {
    text.parse().map_err(|_| format!("invalid integer: {key}"))
}

fn add(body: &mut String, key: &str, value: impl std::fmt::Display) {
    let _ = writeln!(body, "{key}={value}");
}

fn checksum(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::items::{Item, ItemKind, Rarity};
    use std::sync::atomic::{AtomicU32, Ordering};

    static NEXT_ID: AtomicU32 = AtomicU32::new(1);

    fn temp_path() -> PathBuf {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        env::temp_dir()
            .join(format!("termpire-store-test-{}-{id}", std::process::id()))
            .join("save.txt")
    }

    #[test]
    fn saves_and_loads_the_hero_and_depot() {
        let path = temp_path();
        let store = Store::new(&path);
        let mut game = Game::new(99);
        game.depot_mut().slots[0] = Some(Item::from_parts(555, ItemKind::Decor, Rarity::Epic));
        store.save(&game, 1234).expect("save");
        let LoadOutcome::Loaded(saved) = store.load() else {
            panic!("expected loaded save");
        };
        assert_eq!(saved.saved_at, 1234);
        assert_eq!(saved.game, game);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn profile_progress_and_unlocks_survive_save_load() {
        let path = temp_path();
        let store = Store::new(&path);
        let mut game = Game::new(123);
        game.finish_run(crate::game::RunSummary {
            victory: false,
            kills: 520,
            elapsed: 320.0,
            level: 6,
            wave: 2,
            bosses_killed: 1,
            encountered: 0b111,
        });
        store.save(&game, 2222).expect("save");
        let LoadOutcome::Loaded(saved) = store.load() else {
            panic!("expected loaded save");
        };
        assert_eq!(saved.game.profile(), game.profile());
        assert!(saved.game.profile().earned_achievements() >= 4);
        assert!(saved.game.profile().unlocked_count() >= 3);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn corrupt_save_offers_the_previous_backup() {
        let path = temp_path();
        let store = Store::new(&path);
        let first = Game::new(1);
        let second = Game::new(2);
        store.save(&first, 10).expect("first save");
        store.save(&second, 20).expect("second save");
        fs::write(&path, "TERMPIRE 1 nope\nbroken").expect("corrupt");
        let LoadOutcome::Corrupt { backup, .. } = store.load() else {
            panic!("expected corrupt");
        };
        assert_eq!(backup.expect("backup").game, first);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }
}
