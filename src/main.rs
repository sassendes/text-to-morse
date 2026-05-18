use clap::Parser;
use std::fs::OpenOptions;
use std::io::{self, BufRead, IsTerminal, Write};

mod converter;
mod display;
mod morse;

#[derive(Parser)]
#[command(name = "morse-cli")]
#[command(version = "0.1.0")]
#[command(about = "Convert text to Morse code and back with color-coded output")]
#[command(
    long_about = "morse-cli encodes plain text into Morse code and decodes Morse code back to text.\n\
                  Supports letters A-Z, digits 0-9, and common punctuation.\n\
                  In Morse input, separate symbols with spaces and words with ' / '."
)]
struct Cli {
    /// Text to encode, or Morse code to decode (e.g. \"HELLO\" or \".... . .-.. .-.. ---\")
    input: Option<String>,

    /// Decode Morse code back to text instead of encoding
    #[arg(short = 'd', long = "decode")]
    decode: bool,

    /// Save output to a file (appends if file exists)
    #[arg(short = 'o', long = "output", value_name = "FILE")]
    output: Option<String>,

    /// Enter interactive mode — keep converting until Ctrl+C
    #[arg(short = 'i', long = "interactive")]
    interactive: bool,
}

fn convert_and_display(input: &str, decode: bool) -> Option<String> {
    let result = if decode {
        converter::decode(input)
    } else {
        converter::encode(input)
    };

    match result {
        Ok(converted) => {
            if decode {
                display::print_decoded(&converted);
            } else {
                display::print_morse(&converted);
            }
            Some(converted)
        }
        Err(e) => {
            display::print_error(&e);
            None
        }
    }
}

fn save_to_file(path: &str, input: &str, output: &str) {
    let result = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut f| {
            writeln!(f, "Input:  {}", input)?;
            writeln!(f, "Output: {}", output)?;
            writeln!(f)
        });

    match result {
        Ok(_) => display::print_info(&format!("Saved to '{}'", path)),
        Err(e) => display::print_error(&format!("Failed to write '{}': {}", path, e)),
    }
}

fn run_single(input: &str, decode: bool, output_file: Option<&str>) {
    let label = if decode { "DECODE" } else { "ENCODE" };
    display::print_section(label);

    if let Some(converted) = convert_and_display(input, decode) {
        if let Some(path) = output_file {
            save_to_file(path, input, &converted);
        }
    }
    println!();
}

fn run_interactive(decode: bool, output_file: Option<&str>) {
    let mode = if decode { "DECODE" } else { "ENCODE" };
    display::print_section(&format!("INTERACTIVE {} MODE", mode));
    display::print_interactive_help(decode);

    let stdin = io::stdin();
    loop {
        display::print_prompt(decode);
        io::stdout().flush().ok();

        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {
                let input = line.trim();
                if input.is_empty() {
                    continue;
                }
                if let Some(converted) = convert_and_display(input, decode) {
                    if let Some(path) = output_file {
                        save_to_file(path, input, &converted);
                    }
                }
                println!();
            }
            Err(e) => {
                display::print_error(&format!("Read error: {}", e));
                break;
            }
        }
    }
}

fn main() {
    let cli = Cli::parse();

    display::print_banner();

    if cli.interactive {
        run_interactive(cli.decode, cli.output.as_deref());
        return;
    }

    if let Some(input) = &cli.input {
        run_single(input, cli.decode, cli.output.as_deref());
        return;
    }

    // Pipe / stdin mode
    if !io::stdin().is_terminal() {
        let stdin = io::stdin();
        for line in stdin.lock().lines() {
            match line {
                Ok(l) if !l.trim().is_empty() => {
                    run_single(l.trim(), cli.decode, cli.output.as_deref());
                }
                Ok(_) => {}
                Err(e) => {
                    display::print_error(&format!("Read error: {}", e));
                    std::process::exit(1);
                }
            }
        }
        return;
    }

    display::print_error("No input provided. Use --help for usage, or -i for interactive mode.");
    std::process::exit(1);
}
