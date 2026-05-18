use colored::Colorize;

pub fn print_banner() {
    println!();
    println!("{}", "  ================================".bright_cyan());
    println!("{}", "   .-.  MORSE CODE CONVERTER  .-. ".bright_cyan().bold());
    println!("{}", "  ================================".bright_cyan());
    println!();
}

pub fn print_section(label: &str) {
    println!("{}", format!("  [ {} ]", label).bright_blue().bold());
}

pub fn print_morse(morse: &str) {
    print!("  ");
    for ch in morse.chars() {
        match ch {
            '.' => print!("{}", ".".bright_cyan().bold()),
            '-' => print!("{}", "-".bright_yellow().bold()),
            ' ' => print!(" "),
            '/' => print!("{}", "/".white().dimmed()),
            _ => print!("{}", ch),
        }
    }
    println!();
}

pub fn print_decoded(text: &str) {
    println!("  {}", text.bright_green().bold());
}

pub fn print_error(msg: &str) {
    eprintln!("  {} {}", "[ERROR]".bright_red().bold(), msg.red());
}

pub fn print_info(msg: &str) {
    println!("  {} {}", "[INFO]".bright_blue(), msg.bright_white());
}

pub fn print_prompt(decode: bool) {
    if decode {
        print!("{}", "morse> ".bright_yellow().bold());
    } else {
        print!("{}", "text>  ".bright_green().bold());
    }
}

pub fn print_interactive_help(decode: bool) {
    let hint = if decode {
        "Enter morse code (use spaces between symbols, ' / ' between words)"
    } else {
        "Enter text to encode (letters, numbers, and basic punctuation)"
    };
    println!("  {}", hint.bright_black());
    println!("  {}", "Press Ctrl+C to exit.".bright_black());
    println!();
}
