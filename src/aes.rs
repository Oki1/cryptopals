use super::util::*;
use aes::Aes128;
use aes::cipher::{KeyInit, BlockCipherDecrypt,BlockCipherEncrypt, Array};

impl Blob {
    pub fn decrypt_aes_ecb_unpadded(&mut self, key: &Blob) {
        let cipher = Aes128::new_from_slice(key).unwrap();

        let (blocks, remainder) = self.as_chunks_mut::<16>();
        assert_eq!(remainder.len(), 0);

        cipher.decrypt_blocks(Array::cast_slice_from_core_mut( blocks));
    }

    pub fn to_decrypted_aes_ecb(&self, key: &Blob) -> Blob {
        let mut out = self.clone();
        out.decrypt_aes_ecb_unpadded(key);
        out.unpad_pkcs7();
        out
    }

    pub fn to_encrypted_aes_ecb(&self, key: &Blob) -> Blob {
        let mut out = self.clone();
        out.pad_pkcs7(16);
        let cipher = Aes128::new_from_slice(key).unwrap();

        let (blocks, remainder) = out.as_chunks_mut::<16>();
        assert_eq!(remainder.len(), 0);

        cipher.encrypt_blocks(Array::cast_slice_from_core_mut(blocks));

        out
    }

    pub fn to_decrypted_aes_cbc(&self, key: &Blob, initialization_vector: &[u8;16]) -> Blob {
        let mut out = self.clone();

        let cipher = Aes128::new_from_slice(key).unwrap();
        let (blocks, remainder) = out.as_chunks_mut::<16>();
        assert_eq!(remainder.len(), 0);

        let mut last_cipherblock = *initialization_vector;
        
        for block in blocks {
            let cipherblock = block.clone();
            cipher.decrypt_block(Array::cast_from_core_mut(block));
            // xor with prevous cyphertext (or IV at start)
            raw_inplace_xor(block, &last_cipherblock);
            last_cipherblock = cipherblock;
        }

        out
    }
}
