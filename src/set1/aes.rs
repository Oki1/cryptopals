use super::util::*;
use aes::Aes128;
use aes::cipher::{KeyInit, BlockCipherDecrypt, Array};

impl Blob {
#[warn(non_snake_case)]
    pub fn decipher_AES_ECB(&self, key: &Blob) -> Blob {
        let mut out = self.clone();
        let cipher = Aes128::new_from_slice(key).unwrap();

        let (blocks, remainder) = out.as_chunks_mut::<16>();
        assert_eq!(remainder.len(), 0);

        cipher.decrypt_blocks(Array::cast_slice_from_core_mut( blocks));

        out
    }
}
