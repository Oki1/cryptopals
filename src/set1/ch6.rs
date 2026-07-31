use crate::util::{Blob, hamming_distance, score_english_text};
use std::fs;


pub fn solve() {
    // test correctness of hamming distance code
    assert_eq!(hamming_distance(&Blob::new("this is a test"), 
            &Blob::new("wokka wokka!!!")), 37);

    const FILE_NAME: &str = "6.txt";
    let encrypted_b64: String = fs::read_to_string(FILE_NAME).expect("Opening or reading file failed!");
    let ciphertext = Blob::from_b64(&encrypted_b64);
    
    // pick key size with the smallest hamming distance between first two chunks
    const MAX_KEYSIZE: usize = 50;
    //average hamming distance first three windows
    let hamming_normalized = |keysize| -> f64 {
        const NUMBER_OF_GROUPS: usize = 4;
        let chunks: Vec<_> = ciphertext
            .chunks(keysize)
            .take(NUMBER_OF_GROUPS)
            .map(Blob::new)
            .collect();
        let mut avg:f64 = 0.0;
        for c1 in &chunks {
            for c2 in &chunks {
                avg += hamming_distance(&c1, &c2) as f64;
            }
        }
        avg/keysize as f64
    };

    let keysize: usize = (2..MAX_KEYSIZE)
        .min_by(|&a, &b| {
            hamming_normalized(a as usize).partial_cmp(&hamming_normalized(b as usize)).unwrap()
        }).unwrap();
    
    let subplain: Vec<String> = (0..keysize).map(|i| { // get every keysize-th character at all offsets
        let column:Vec<u8> = ciphertext
            .iter()
            .skip(i)
            .step_by(keysize)
            .copied()
            .collect();
        Blob::new(column)
    }) 
    .map(|subcipher| { // map each subcipher to a character xor
        (0..=128).map(|ch: u8| {
        let key = Blob::new(vec!(ch));
        String::from_utf8_lossy(subcipher.repetition_xor(&key).data.as_slice()).to_string()
        }).max_by_key(score_english_text).unwrap()
    }).collect();


    
    let result: String = (0..subplain[0].len())
        .map(|i| {
            subplain.iter()
                .filter(|plain| plain.len() > i)
                .fold(String::new(), |acc, plain| {
                    format!("{}{}", acc, plain.chars().nth(i).unwrap())
                })
        }).collect();
    println!("Ch6 decrypted text:\"{:?}...\"", result.chars().take(50).collect::<String>());
}
