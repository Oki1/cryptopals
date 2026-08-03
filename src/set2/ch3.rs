use fastrand;
use crate::util::{Blob};
use std::iter;

fn randomized_aes_key() -> [u8; 16] {
    let mut key: [u8; 16] = [0;16];
    fastrand::fill(&mut key);
    return key
}

fn encryption_oracle(input: &Blob) -> Blob {
    /*
     pad input with 5-10 random bytes on each side
    generate random aes key
    encrypt under either cbc or ecb (with a 50/50 chance, with random IV on cbc)
     */
    let padded;
    // pad with random prefix and suffix
    {
        let prefix = iter::repeat_with(|| fastrand::u8(0..=u8::MAX)) //prefix 
            .take(fastrand::usize(5..=10));
        let suffix = iter::repeat_with(|| fastrand::u8(0..=u8::MAX))
                .take(fastrand::usize(5..=10));
        padded = Blob::new(prefix.chain(input.iter().cloned()).chain(suffix).collect::< Vec<_> >());
    }
    
    let key = Blob::new(randomized_aes_key());
    if fastrand::bool() { // use ecb
        println!("ORACLE CHOSE ECB");
        return padded.to_encrypted_aes_ecb(&key);
    } else {
        let iv: [u8;16] = randomized_aes_key();
        println!("ORACLE CHOSE CBC");
        return padded.to_encrypted_aes_cbc(&key, &iv);
    }
}

pub fn solve() {
    //check correctness of encryption of cbc
    {
        let test = Blob::new("this is a test hello");
        let key = Blob::new(randomized_aes_key());
        let iv = randomized_aes_key();
        let enc = test.to_encrypted_aes_cbc(&key, &iv);
        let dec = enc.to_decrypted_aes_cbc(&key, &iv);
        assert_eq!(dec, test);
    }
    let ciphertext = encryption_oracle(&Blob::new("AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"));
    if ciphertext.is_ecb() {
        println!("Detected ciphertext encrypted with ECB");
    } else {
        println!("Detected ciphertext encrypted with CBC");

    }
}
