use crate::util::{Blob, score_english_text};
use std::fs;

pub fn solve() {
    const FILE_NAME: &str = "4.txt";
    let raw_contents: String = fs::read_to_string(FILE_NAME).expect("Opening or reading file failed!");

    let blobs: Vec<Blob> = raw_contents
        .split("\n")
        .map(Blob::from_hex)
        .collect();

    let best = blobs.iter()
        .map(|blob| {
            (0..=128)
            .map(|c| {
                let key = Blob::new(vec![c as u8]);
                String::from_utf8_lossy(blob.repetition_xor(&key).data.as_slice()).to_string()})
            })
        .flatten()
        .max_by_key(score_english_text)
        .unwrap();
    println!("Ch4 decrypted text: \"{best}\"");
}
