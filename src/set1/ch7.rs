use crate::util::{Blob};
use std::fs;

pub fn solve() {
    let mut ciphertext;
    {
        const FILE_NAME: &str = "7.txt";
        let encrypted_b64: String = fs::read_to_string(FILE_NAME).expect("Opening or reading file failed!");
        ciphertext = Blob::from_b64(&encrypted_b64);
    }

    let key = Blob::new("YELLOW SUBMARINE");

    ciphertext.decrypt_aes_ecb_unpadded(&key);
    let plaintext = ciphertext;
    let text = String::from_utf8(plaintext.data).unwrap();


    println!("Ch7 decrypted text: \"{}\"...", text.chars().take(50).collect::<String>());

}
