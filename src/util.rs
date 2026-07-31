use std::ops::{BitXor, Deref, DerefMut};
use std::cmp::{PartialEq};
use std::iter;
use std::fmt;

pub fn hamming_distance (b1: &Blob, b2: &Blob) -> u32 {
    let xored = b1^b2;
    //count 1s in xored result
    xored.data
        .iter()
        .map(|x| x.count_ones())
        .sum()
}

const fn score_digraph(a:char, b:char) -> i64 {
    //punish bad characters
    if !(a.is_ascii() && b.is_ascii()) || a.is_control() {-9999999}
    else {
        match (a, b) {
        ('t', 'h') => 5532, ('h', 'e') => 4657, ('i', 'n') => 3429, ('e', 'r') => 3420, ('a', 'n') => 3005, ('r', 'e') => 2465,
        ('n', 'd') => 2281, ('a', 't') => 2155, ('o', 'n') => 2086, ('n', 't') => 2058, ('h', 'a') => 2040, ('e', 's') => 2033,
        ('s', 't') => 2009, ('e', 'n') => 2005, ('e', 'd') => 1942, ('t', 'o') => 1904, ('i', 't') => 1822, ('o', 'u') => 1820,
        ('e', 'a') => 1720, ('h', 'i') => 1690, ('i', 's') => 1660, ('o', 'r') => 1556, ('t', 'i') => 1231, ('a', 's') => 1211,
        ('t', 'e') => 985,  ('e', 't') => 704,  ('n', 'g') => 668,  ('o', 'f') => 569,  ('a', 'l') => 341,  ('d', 'e') => 332,
        ('s', 'e') => 300,  ('l', 'e') => 298,  ('s', 'a') => 215,  ('s', 'i') => 186,  ('a', 'r') => 157,  ('v', 'e') => 148,
        ('r', 'a') => 137,  ('l', 'd') => 64,   ('u', 'r') => 60,
        _ => 0,
        }
    }
}
//single character frequency is worse, but must be used when not decypering contugious chunks
pub fn score_english_text (input: &String) -> i64 {
const FREQS: &[f64; 58] = &[
    //VIBE CODED NUMBERS
    // 'A'..='Z' (Uppercase, based on word-initial corpus data)
    0.00410, 0.00154, 0.00182, 0.00112, 0.00098, 0.00140, 0.00056, 0.00147, 
    0.00256, 0.00018, 0.00030, 0.00084, 0.00133, 0.00081, 0.00266, 0.00151, 
    0.00008, 0.00098, 0.00235, 0.00560, 0.00042, 0.00029, 0.00193, 0.00002, 
    0.00027, 0.00002,

    // ASCII Gap characters between 'Z' and 'a': '[', '\', ']', '^', '_', '`'
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0,

    // 'a'..='z' (Lowercase distribution across the total corpus)
    0.07881, 0.01439, 0.02684, 0.04104, 0.12260, 0.02150, 0.01944, 0.05881, 
    0.06723, 0.00147, 0.00745, 0.03884, 0.02322, 0.06513, 0.07244, 0.01861, 
    0.00091, 0.05777, 0.06105, 0.08739, 0.02661, 0.00944, 0.02277, 0.00145, 
    0.01905, 0.00071,
];

    input.chars()
        .map(|c| {
            match c as u8 {
                b'A'..=b'z' => (FREQS[(c as u8-b'A') as usize]*1e6_f64) as i64,
                b' ' => 150000, // space good :)
                0..=127 => 0,
                _ => -9999
            }})
        .sum()
}
pub fn score_english_text_digraph (input: &String) -> i64 {
     //loop over all digraphs and calc value
    input
        .chars()
        .zip(input.chars().skip(1))
        .map(|(a,b)| {
            score_digraph(a.to_ascii_lowercase(), b.to_ascii_lowercase())
        })
        .sum()
}



// BLOB stuff
const fn b64_byt(input: usize) -> char {
    const MAPPING : [char; 64] = ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z', 'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '+', '/'];
    return MAPPING[input];
}

const fn byt_b64(c: char) -> Option<usize> {
    match c {
        'A'..='Z' => Some((c as usize) - ('A' as usize)),
        'a'..='z' => Some((c as usize) - ('a' as usize) + 26),
        '0'..='9' => Some((c as usize) - ('0' as usize) + 52),
        '+' => Some(62),
        '/' => Some(63),
        _ => None,
    }
}

pub fn raw_inplace_xor(a: &mut [u8], b: &[u8]) {
    for i in 0..a.len() {
        a[i]^=b[i];
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(transparent)]
pub struct Blob {
    pub data: Vec<u8>,
}

impl Deref for Blob {
    type Target = [u8];
    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

impl DerefMut for Blob {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.data
    }
}

impl<'a, 'b> BitXor<&'b Blob> for &'a Blob {
    type Output = Blob;
    fn bitxor(self, rhs: &'b Blob) -> Self::Output{
        let lhs_len = self.len();
        let rhs_len = rhs.len() ;
        if lhs_len > rhs_len {
            return rhs ^ self;
        } else {
            let lhs_padded = iter::repeat_n(&0x00u8, rhs_len-lhs_len)
                .chain(self.iter());
            Blob::new(lhs_padded
                .zip(rhs.iter())
                .map(|(a,b)| {a^b})
                .collect::<Vec<_>>())
        }
    }
}

impl BitXor for Blob {
    type Output = Blob;
    fn bitxor (self, rhs: Blob) -> Self::Output {
        &self ^ &rhs
    }
}

impl fmt::Display for Blob {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.to_hex())
    }

}

impl Blob {
    pub fn len(&self) -> usize {
        self.data.len()
    }
    pub fn new(data: impl Into<Vec<u8>>) -> Self {
        Self {data: data.into()}
    }            
    pub fn from_hex(hex: &str) -> Self {
        let mut startloc = 0;
        if hex.starts_with("0x") { //skip 0x
            startloc = 2
        }
        Self {data: (startloc..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("Invalid hex")).collect()}
    }

    pub fn to_hex(&self) -> String {
        self.data
        .iter()
        .fold(String::from("0x"), |mut acc, byte| {
            use std::fmt::Write;
            write!(acc, "{:02x}", byte).unwrap();
            acc
        })
    }

    pub fn from_b64(input: &str) -> Self {
        let mut outdata = Vec::new();
        let mut buffer: u32 = 0;
        let mut bits_in_buffer: u8 = 0;

        for val in input.chars().filter_map(byt_b64) {
            buffer = (buffer << 6) | (val as u32);
            bits_in_buffer += 6;
            if bits_in_buffer >= 8 {
                bits_in_buffer -= 8;
                outdata.push((buffer >> bits_in_buffer) as u8);
            }
        }
        Self::new(outdata)
    }
    
    pub fn to_b64(&self) -> String {
        let raw = &self.data;
        //loop over groups of 3 bytes, which is 4 b64 characters
        let mut result = String::with_capacity((raw.len() + 2) / 3 * 4);
        for i in (0..raw.len()).step_by(3) {
            let b24: u32 = (raw[i] as u32)<<16 | (raw[i+1] as u32) << 8 | (raw[i+2] as u32);
            for j in (0..4).rev() {
                result.push(b64_byt((b24>>(6*j) & 0x3f).try_into().unwrap()))
            }
        }
        let remainder = raw.len() % 3;
        let full_bytes_len = raw.len() - remainder;
        match remainder {
            1 => {
                let b24: u32 = (raw[full_bytes_len] as u32) << 16;
                for j in (2..4).rev() {
                    result.push(b64_byt((b24>>(6*j) & 0x3f).try_into().unwrap()))
                }
                result.extend(['=', '=']);
            }
            2 => {
                let b24: u32 = ((raw[full_bytes_len] as u32) << 16) 
                    | ((raw[full_bytes_len + 1] as u32) << 8);
                for j in (1..4).rev() {
                    result.push(b64_byt((b24>>(6*j) & 0x3f).try_into().unwrap()))
                }
                result.push('=');
            }
            _ => {}
        }
        result
    }

    pub fn repetition_xor(&self, key: &Blob) -> Blob {
        let llen = self.len();
        let rlen = key.len();
        let mut rhs;
        if rlen>llen {
            rhs = Blob::new(key.data.clone());
        } else {
            rhs = Blob::new(key.data.repeat(llen/rlen+1));
        }
        rhs.data.truncate(llen);
        self ^ &rhs
    }

    pub fn pad_pkcs7(&mut self, block_size: usize) {
        let size = self.len();
        let to_pad = block_size - (size%block_size);
        self.data.extend(iter::repeat_n(to_pad as u8, to_pad));
        if to_pad == 0 {
            self.data.extend(iter::repeat_n(block_size as u8, block_size));
        }
    }
    
    pub fn unpad_pkcs7(&mut self) {
        let to_remove: usize= *self.last().unwrap() as usize;
        self.data.truncate(self.len()-to_remove);        
    }
}


