use super::*;
fn from_hex(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("Invalid hex"))
        .collect()
}

pub fn solve() -> String {
    let input:&[u8] = &from_hex("1c0111001f010100061a024b53535009181c");
    let xord: &[u8] = &from_hex("686974207468652062756c6c277320657965");
    let out: String = to_hex(input&xord);
    println!("{}", out);
    return out;
}

