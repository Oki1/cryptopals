use crate::util::{Blob};
use std::fs;
use std::collections::HashSet;

pub fn solve() {
    let ciphertexts: Vec<_> ;
    {
        const FILE_NAME: &str = "8.txt";
        let lines: String = fs::read_to_string(FILE_NAME).expect("Opening or reading file failed!");
        ciphertexts= lines.split("\n").filter(|x| x.len()>0).map(|line| 
        {
            Blob::from_hex(&line)
        }).collect();
    }

    // count the number of duplicate chunks
    for (i, cipher) in ciphertexts.iter().enumerate() {
        let (blocks, _) = cipher.as_chunks::<16>();
        let blocks_number:i32 = blocks.len() as i32;
        let number_unique:i32 = HashSet::<[u8;16]>::from_iter(blocks.iter().cloned()).len() as i32;
        let repeated: i32 = blocks_number-number_unique;
        if repeated > 0 {
            println!("Ciphertext {} seems to be AES ECB encrypted", i);
        }
    }


    //println!("Ch7 decrypted text: \"{}\"...", text.chars().take(50).collect::<String>());

}
