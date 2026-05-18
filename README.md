# morse-cli

A fast, color-coded command-line tool for converting text to Morse code and back, written in Rust.

## Features

- **Encode** — convert any text to Morse code
- **Decode** — convert Morse code back to readable text
- **Color output** — dots in cyan, dashes in yellow for easy reading
- **Supports** letters (A–Z), digits (0–9), and common punctuation
- **Save to file** — write results with `--output`
- **Interactive mode** — keep converting in a REPL-style loop
- **Pipe-friendly** — reads from stdin when input is piped

---

## Installation

```bash
git clone https://github.com/you/morse-cli
cd morse-cli
cargo build --release
# binary at ./target/release/morse-cli
```

Or install globally:

```bash
cargo install --path .
```

---

## Usage

```
morse-cli [OPTIONS] [INPUT]
```

### Options

| Flag | Short | Description |
|------|-------|-------------|
| `--decode` | `-d` | Decode Morse code back to text |
| `--output <FILE>` | `-o` | Append results to a file |
| `--interactive` | `-i` | Start interactive (REPL) mode |
| `--help` | `-h` | Show help |
| `--version` | `-V` | Show version |

---

## Examples

### Encode text

```bash
morse-cli "HELLO WORLD"
# .... . .-.. .-.. --- / .-- --- .-. .-.. -..
```

### Decode Morse code

```bash
morse-cli --decode "... --- ..."
# SOS
```

### Save output to a file

```bash
morse-cli "RUST IS GREAT" --output results.txt
```

### Interactive mode

```bash
morse-cli --interactive
```

```
  === INTERACTIVE ENCODE MODE ===
  Enter text to encode (letters, numbers, and basic punctuation)
  Press Ctrl+C to exit.

text>  hello
  .... . .-.. .-.. ---

text>  SOS
  ... --- ...
```

### Interactive decode mode

```bash
morse-cli -i -d
```

```
text>  ... --- ...
  SOS
```

### Pipe from stdin

```bash
echo "MORSE CODE" | morse-cli
echo "-- --- .-. ... . / -.-. --- -.. ." | morse-cli -d
```

---

## Morse Code Reference

### Letters

| Letter | Code | Letter | Code |
|--------|------|--------|------|
| A | `.-` | N | `-.` |
| B | `-...` | O | `---` |
| C | `-.-.` | P | `.--.` |
| D | `-..` | Q | `--.-` |
| E | `.` | R | `.-.` |
| F | `..-.` | S | `...` |
| G | `--.` | T | `-` |
| H | `....` | U | `..-` |
| I | `..` | V | `...-` |
| J | `.---` | W | `.--` |
| K | `-.-` | X | `-..-` |
| L | `.-..` | Y | `-.--` |
| M | `--` | Z | `--..` |

### Numbers

| Digit | Code | Digit | Code |
|-------|------|-------|------|
| 0 | `-----` | 5 | `.....` |
| 1 | `.----` | 6 | `-....` |
| 2 | `..---` | 7 | `--...` |
| 3 | `...--` | 8 | `---..` |
| 4 | `....-` | 9 | `----.` |

### Punctuation

| Symbol | Code |
|--------|------|
| `.` | `.-.-.-` |
| `,` | `--..--` |
| `?` | `..--..` |
| `!` | `-.-.--` |
| `/` | `-..-.` |
| `(` | `-.--. ` |
| `)` | `-.--.-` |
| `&` | `.-...` |
| `:` | `---...` |
| `=` | `-...-` |
| `+` | `.-.-.` |
| `-` | `-....-` |
| `"` | `.-..-.` |
| `@` | `.--.-.` |
| `$` | `...-..-` |

---

## Morse Code Format

- Symbols within a word are separated by a **single space**: `.- -.`
- Words are separated by **` / `** (space-slash-space): `.- -. / -. ---`

---

## Demo

> _Screenshot placeholder — add a terminal screenshot here_

---

## License

MIT
