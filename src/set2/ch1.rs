use crate::util::Blob;

pub fn solve() {
    let mut sub = Blob::new("YELLOW SUBMARINE");
    sub.pad_pkcs7(20);

    assert_eq!(sub, Blob::new("YELLOW SUBMARINE\x04\x04\x04\x04"));
    println!("Ch1 is correct!");
}
