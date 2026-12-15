mod k;
#[link(name = "crypto_k", kind = "static")]
extern "C" {}

#[derive(Clone, Debug)]
pub struct AgentStream([u32; 33]);

impl AgentStream {
    pub fn new(seed: u64, label: &str) -> Self {
        let mut state = Self([0; 33]);
        assert!(k::crypto_new(seed, label.as_bytes(), &mut state.0).unwrap());
        state
    }

    #[cfg(test)]
    fn keyed(key: [u8; 32], nonce: [u8; 12], counter: u32) -> Self {
        let mut state = Self([0; 33]);
        assert!(k::crypto_keyed(&key, &nonce, counter, &mut state.0).unwrap());
        state
    }

    pub fn fill(&mut self, dst: &mut [u8]) {
        assert!(k::crypto_fill(&mut self.0, dst).unwrap());
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sha {
    Sha256,
    Sha384,
    Sha512,
}

pub fn digest(sha: Sha, data: &[u8]) -> Vec<u8> {
    let bits = match sha {
        Sha::Sha256 => 256,
        Sha::Sha384 => 384,
        Sha::Sha512 => 512,
    };
    let mut dst = vec![0; 64];
    let n = k::crypto_digest(bits, data, &mut dst).unwrap();
    assert_ne!(n, 0);
    dst.truncate(n as usize);
    dst
}
pub const MAX_RANDOM_BYTES: usize = 65536;

pub fn format_uuid(bytes: [u8; 16]) -> String {
    let mut dst = vec![0; 36];
    assert_eq!(k::crypto_format_uuid(&bytes, &mut dst).unwrap(), 36);
    String::from_utf8(dst).unwrap()
}
