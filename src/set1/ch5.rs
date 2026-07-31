use crate::util::Blob;

pub fn solve() {
    let work: String = String::from("Burning 'em, if you ain't quick and nimble
I go crazy when I hear a cymbal");
    let key = String::from("ICE");
    let work_blob = Blob::new(work.clone());
    let key_blob = Blob::new(key.clone());
    let xored = work_blob.repetition_xor(&key_blob);
    println!("\"{}\" xor repeated with key \"{}\" = {}", work, key, xored.to_hex());
    assert_eq!(xored.to_hex(), "0x0b3637272a2b2e63622c2e69692a23693a2a3c6324202d623d63343c2a26226324272765272a282b2f20430a652e2c652a3124333a653e2b2027630c692b20283165286326302e27282f");
    println!("Ch5 is correct!");
}
