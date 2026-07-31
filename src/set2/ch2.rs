use crate::util::{Blob};

use std::fs;

pub fn solve() {
    // test aes ecb implementation
    {
        const KEY_TEXT: &str= "Corny on the bob";
        const PLAINTEXT: &str= "This is a very long string that will be used to test the aes ecb implementation and check if padding is correctly handeled";
        let b = Blob::new(PLAINTEXT);
        let key = Blob::new(KEY_TEXT);
        let ciphertext = b.to_encrypted_aes_ecb(&key);
        let decrypted = ciphertext.to_decrypted_aes_ecb(&key);
        assert_eq!(decrypted, b);
    }

    let mut ciphertext;
    {
        const FILE_NAME: &str = "10.txt";
        let encrypted_b64: String = fs::read_to_string(FILE_NAME).expect("Opening or reading file failed!");
        ciphertext = Blob::from_b64(&encrypted_b64);
    }

    let key = Blob::new("YELLOW SUBMARINE");
    const IV: [u8; 16]= [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0];
    let plaintext = ciphertext.to_decrypted_aes_cbc(&key, &IV);
    let text = String::from_utf8(plaintext.data).unwrap();

    println!("{}...", text.chars().take(30).collect::<String>());
}
