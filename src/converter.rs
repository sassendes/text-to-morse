use crate::morse::{decode_map, encode_map};

pub fn encode(text: &str) -> Result<String, String> {
    let map = encode_map();
    let mut result_words = Vec::new();

    for word in text.split_whitespace() {
        let mut codes = Vec::new();
        for ch in word.chars() {
            let upper = ch.to_uppercase().next().unwrap_or(ch);
            match map.get(&upper) {
                Some(&code) => codes.push(code),
                None => {
                    return Err(format!(
                        "Unsupported character: '{}' (U+{:04X})",
                        ch, ch as u32
                    ))
                }
            }
        }
        result_words.push(codes.join(" "));
    }

    if result_words.is_empty() {
        return Err("Input is empty".to_string());
    }

    Ok(result_words.join(" / "))
}

pub fn decode(morse: &str) -> Result<String, String> {
    let map = decode_map();
    let mut words = Vec::new();

    for word_morse in morse.split(" / ") {
        let codes: Vec<&str> = word_morse.split_whitespace().collect();
        if codes.is_empty() {
            continue;
        }
        let mut chars = String::new();
        for code in codes {
            match map.get(code) {
                Some(&ch) => chars.push(ch),
                None => return Err(format!("Unknown morse sequence: '{}'", code)),
            }
        }
        words.push(chars);
    }

    if words.is_empty() {
        return Err("Input is empty".to_string());
    }

    Ok(words.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_sos() {
        assert_eq!(encode("SOS").unwrap(), "... --- ...");
    }

    #[test]
    fn test_encode_multiword() {
        assert_eq!(encode("HI HO").unwrap(), ".... .. / .... ---");
    }

    #[test]
    fn test_decode_sos() {
        assert_eq!(decode("... --- ...").unwrap(), "SOS");
    }

    #[test]
    fn test_decode_multiword() {
        assert_eq!(decode(".... .. / .... ---").unwrap(), "HI HO");
    }

    #[test]
    fn test_roundtrip() {
        let original = "HELLO WORLD";
        let encoded = encode(original).unwrap();
        let decoded = decode(&encoded).unwrap();
        assert_eq!(decoded, original);
    }

    #[test]
    fn test_numbers() {
        assert_eq!(encode("42").unwrap(), "....- ..---");
    }

    #[test]
    fn test_unsupported_char() {
        assert!(encode("hello 🦀").is_err());
    }

    #[test]
    fn test_unknown_sequence() {
        assert!(decode("..........").is_err());
    }
}
