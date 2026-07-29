use util::*;
const fn b64_byt(input: usize) -> char {
    const MAPPING : [char; 64] = [
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z', 'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '+', '/'
    ];
    return MAPPING[input];
}

fn to_b64(raw: &[u8]) -> String {
    //loop over groups of 3 bytes, which is 4 b64 characters
    let mut result = String::with_capacity((raw.len() + 2) / 3 * 4);
    for i in (0..raw.len()).step_by(3) {
        let b24: u32 = (raw[i] as u32)<<16 | (raw[i+1] as u32) << 8 | (raw[i+2] as u32);
        let c1 = b64_byt((b24>>18 & 0x3f).try_into().unwrap());
        let c2 = b64_byt((b24>>12 & 0x3f).try_into().unwrap());
        let c3 = b64_byt((b24>>6 & 0x3f).try_into().unwrap());
        let c4 = b64_byt((b24 & 0x3f).try_into().unwrap());
        result.extend([c1, c2, c3, c4]);
    }
    let remainder = raw.len() % 3;
    let full_bytes_len = raw.len() - remainder;
    match remainder {
        1 => {
            let b24: u32 = (raw[full_bytes_len] as u32) << 16;
            result.push(b64_byt(((b24 >> 18) & 0x3F).try_into().unwrap()));
            result.push(b64_byt(((b24 >> 12) & 0x3F).try_into().unwrap()));
            result.push('=');
            result.push('=');
        }
        2 => {
            let b24: u32 = ((raw[full_bytes_len] as u32) << 16) 
                | ((raw[full_bytes_len + 1] as u32) << 8);
            result.push(b64_byt(((b24 >> 18) & 0x3F).try_into().unwrap()));
            result.push(b64_byt(((b24 >> 12) & 0x3F).try_into().unwrap()));
            result.push(b64_byt(((b24 >> 6) & 0x3F).try_into().unwrap()));
            result.push('=');
        }
        _ => {}
    }

    result
}

pub fn from_hex(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("Invalid hex"))
        .collect()
}

pub fn to_hex(raw: &[u8]) -> String {
    format!("{:x}", raw)
}

pub fn solve() -> String {
    let input: &[u8] = &from_hex("49276d206b696c6c696e6720796f757220627261696e206c696b65206120706f69736f6e6f7573206d757368726f6f6d");
    println!("{:02X?}", input);
    let ret: String = to_b64(input);
    println!("{}", ret);
    assert_eq!(ret, "SSdtIGtpbGxpbmcgeW91ciBicmFpbiBsaWtlIGEgcG9pc29ub3VzIG11c2hyb29t");
    return ret;
}
