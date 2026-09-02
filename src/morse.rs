use std::collections::HashMap;
use std::sync::OnceLock;
// can be an enum
//   |
//   \/
pub const MORSE_TABLE: &[(char, &str)] = &[
    // Letters
    ('A', ".-"),
    ('B', "-..."),
    ('C', "-.-."),
    ('D', "-.."),
    ('E', "."),
    ('F', "..-."),
    ('G', "--."),
    ('H', "...."),
    ('I', ".."),
    ('J', ".---"),
    ('K', "-.-"),
    ('L', ".-.."),
    ('M', "--"),
    ('N', "-."),
    ('O', "---"),
    ('P', ".--."),
    ('Q', "--.-"),
    ('R', ".-."),
    ('S', "..."),
    ('T', "-"),
    ('U', "..-"),
    ('V', "...-"),
    ('W', ".--"),
    ('X', "-..-"),
    ('Y', "-.--"),
    ('Z', "--.."),
    // Numbers
    ('0', "-----"),
    ('1', ".----"),
    ('2', "..---"),
    ('3', "...--"),
    ('4', "....-"),
    ('5', "....."),
    ('6', "-...."),
    ('7', "--..."),
    ('8', "---.." ),
    ('9', "----."),
    // Punctuation
    ('.', ".-.-.-"),
    (',', "--..--"),
    ('!', "-.-.--"),
    ('?', "..--.."),
    ('\'', ".----."),
    ('/', "-..-."),
    ('(', "-.--."),
    (')', "-.--.-"),
    ('&', ".-..."),
    (':', "---..."),
    (';', "-.-.-."),
    ('=', "-...-"),
    ('+', ".-.-."),
    ('-', "-....-"),
    ('_', "..--.-"),
    ('"', ".-..-."),
    ('$', "...-..-"),
    ('@', ".--.-."),
];

static ENCODE_MAP: OnceLock<HashMap<char, &'static str>> = OnceLock::new();
static DECODE_MAP: OnceLock<HashMap<&'static str, char>> = OnceLock::new();

pub fn encode_map() -> &'static HashMap<char, &'static str> {
    ENCODE_MAP.get_or_init(|| MORSE_TABLE.iter().cloned().collect())
}

pub fn decode_map() -> &'static HashMap<&'static str, char> {
    DECODE_MAP.get_or_init(|| MORSE_TABLE.iter().map(|&(c, m)| (m, c)).collect())
}
