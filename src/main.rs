use std::env;
use std::error::Error;
use std::path::PathBuf;
use std::process::ExitCode;

use termforge::Engine;
use termpire::app::App;
use termpire::clock::{seed_from_clock, unix_now};
use termpire::store::Store;

const USAGE: &str = "\
TERMPIRE - a bullet-heaven survivor game for your terminal

USAGE:
    termpire [--save <PATH>]

OPTIONS:
    --save <PATH>    Use a specific save file
    -h, --help       Show this help
    -V, --version    Show the version

ENVIRONMENT:
    TERMPIRE_SAVE              Save file path when --save is not given
    XDG_DATA_HOME              Base for the default save location
    NO_COLOR                   Disable colors
    TERMFORGE_GPU=0            Force the CPU renderer (default: auto GPU)
    TERMFORGE_RESOLUTION=half  Use classic half-block cells (default: HD 2×2)
    TERMFORGE_GRAPHICS=cell    Disable Kitty graphics (auto in Ghostty/Kitty/WezTerm)
    TERMFORGE_DEBUG=1          Start with the F3 engine debug overlay visible
    TERMFORGE_LOG=1|<PATH>     Write engine diagnostics (startup, backend, exit stats)
";

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Run(Option<PathBuf>),
    Help,
    Version,
}

fn main() -> ExitCode {
    let command = match parse_args(env::args().skip(1)) {
        Ok(command) => command,
        Err(error) => {
            eprintln!("termpire: {error}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };

    match command {
        Command::Help => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        Command::Version => {
            println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Command::Run(save_path) => {
            let store = save_path.map_or_else(Store::from_env, Store::new);
            match run(store) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("termpire: {error}");
                    ExitCode::FAILURE
                }
            }
        }
    }
}

fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Command, String> {
    let mut save_path = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Command::Help),
            "-V" | "--version" => return Ok(Command::Version),
            "--save" => {
                let path = args
                    .next()
                    .ok_or_else(|| "--save needs a path".to_string())?;
                if path.is_empty() {
                    return Err("--save needs a non-empty path".to_string());
                }
                save_path = Some(PathBuf::from(path));
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(Command::Run(save_path))
}

fn run(store: Store) -> Result<(), Box<dyn Error>> {
    let now = unix_now();
    let mut app = App::new(store, now, seed_from_clock(now));
    let result = {
        let mut engine = Engine::start()?;
        engine.run_game(&mut app)
    };
    result?;
    if let Some(warning) = app.exit_warning() {
        eprintln!("termpire: {warning}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Command, String> {
        parse_args(args.iter().map(|arg| (*arg).to_string()))
    }

    #[test]
    fn parses_cli_arguments() {
        assert_eq!(parse(&[]), Ok(Command::Run(None)));
        assert_eq!(
            parse(&["--save", "hero.save"]),
            Ok(Command::Run(Some(PathBuf::from("hero.save"))))
        );
        assert_eq!(parse(&["--help"]), Ok(Command::Help));
        assert_eq!(parse(&["-V"]), Ok(Command::Version));
        assert!(parse(&["--save"]).is_err());
        assert!(parse(&["--wat"]).is_err());
    }
}
