use crate::util::Blob;
pub fn solve() {
    let input = Blob::from_hex("0x1c0111001f010100061a024b53535009181c");
    let key = Blob::from_hex("0x686974207468652062756c6c277320657965");
    let expected = Blob::from_hex("0x746865206b696420646f6e277420706c6179");
    
    let sol = &input ^ &key;
    println!("{}^{} = {}", input, key, sol);
    assert_eq!(expected, sol);
    println!("Ch2 is correct!");
}
