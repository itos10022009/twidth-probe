use std::env;
use std::io;
use std::process::ExitCode;
use twidth::error::ProbeError;
use twidth::{parse_positive, resolve_width, wrap_reader, DEFAULT_FALLBACK};

struct Cli {
    width: Option<usize>,
    fallback: usize,
    help: bool,
}

fn parse_args() -> Result<Cli, ProbeError> {
    let mut args = env::args().skip(1);
    let mut cli = Cli {
        width: None,
        fallback: DEFAULT_FALLBACK,
        help: false,
    };

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--width" => {
                let raw = args.next().ok_or(ProbeError::MissingValue("--width"))?;
                cli.width = Some(parse_positive(&raw, "--width")?);
            }
            "--fallback" => {
                let raw = args.next().ok_or(ProbeError::MissingValue("--fallback"))?;
                cli.fallback = parse_positive(&raw, "--fallback")?;
            }
            "-h" | "--help" => cli.help = true,
            other => return Err(ProbeError::UnknownArgument(other.to_string())),
        }
    }

    Ok(cli)
}

fn print_help() {
    println!("twidth wraps standard input to the detected terminal width.");
    println!();
    println!("Usage: twidth [--width N] [--fallback N]");
    println!();
    println!("  --width N      use N columns without probing");
    println!("  --fallback N   use N when probing fails (default {DEFAULT_FALLBACK})");
    println!("  -h, --help     show this help");
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("twidth: {err}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<(), ProbeError> {
    let cli = parse_args()?;
    if cli.help {
        print_help();
        return Ok(());
    }
    let width = resolve_width(cli.width, cli.fallback)?;
    wrap_reader(io::stdin().lock(), io::stdout().lock(), width)
}
