use super::util::{Blob, score_english_text};

pub fn solve() {
    let ciphertext = Blob::from_hex("0x1b37373331363f78151b7f2b783431333d78397828372d363c78373e783a393b3736");

    let best =  (b'A'..=b'z')
        .map(|c| {
            let key = Blob::new(vec![c as u8]);
            String::from_utf8_lossy(ciphertext.repetition_xor(&key).data.as_slice()).to_string()})
        .max_by_key(score_english_text).unwrap();

    println!("Ch3 decrypted text: \"{}\"", best);
}
