use crate::util::Blob;

pub fn solve() {
    let input = Blob::
        from_hex("0x49276d206b696c6c696e6720796f757220627261696e206c696b65206120706f69736f6e6f7573206d757368726f6f6d");
    let ret: String = input.to_b64();
    println!("{} {}", input.to_hex(), ret);

    assert_eq!(ret, "SSdtIGtpbGxpbmcgeW91ciBicmFpbiBsaWtlIGEgcG9pc29ub3VzIG11c2hyb29t");
    println!("Ch1 is correct!");
}
