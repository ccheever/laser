mod k;
#[link(name = "crypto_k", kind = "static")]
extern "C" {}

#[derive(Clone)]
pub struct AgentStream([u32; 33]);

// The fields Rust's derived Debug prints: the sixteen input words, the cached
// block as bytes and the count of its bytes used.
impl std::fmt::Debug for AgentStream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut state = [0u32; 16];
        state.copy_from_slice(&self.0[..16]);
        let mut block = [0u8; 64];
        for (i, word) in self.0[16..32].iter().enumerate() {
            block[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
        }
        f.debug_struct("AgentStream")
            .field("state", &state)
            .field("block", &block)
            .field("used", &(self.0[32] as usize))
            .finish()
    }
}

impl AgentStream {
    pub fn new(seed: u64, label: &str) -> Self {
        let mut state = Self([0; 33]);
        // Only the first 12 bytes of `label` enter the nonce; slice at a UTF-8
        // boundary >= 12 when longer than a 32-bit K slice length so K still
        // validates UTF-8 and truncates to 12 bytes.
        let bytes = if label.len() > 15 {
            let mut end = 12;
            while end < label.len() && !label.is_char_boundary(end) {
                end += 1;
            }
            &label.as_bytes()[..end]
        } else {
            label.as_bytes()
        };
        assert!(k::crypto_new(seed, bytes, &mut state.0).unwrap());
        state
    }

    #[cfg(test)]
    fn keyed(key: [u8; 32], nonce: [u8; 12], counter: u32) -> Self {
        let mut state = Self([0; 33]);
        assert!(k::crypto_keyed(&key, &nonce, counter, &mut state.0).unwrap());
        state
    }

    pub fn fill(&mut self, dst: &mut [u8]) {
        // A K length is 32 bits. A longer destination is filled in pieces,
        // which draw the same bytes in the same order.
        for piece in dst.chunks_mut(1 << 30) {
            assert!(k::crypto_fill(&mut self.0, piece).unwrap());
        }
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
    // A K length is 32 bits. Longer input is hashed in parts of whole blocks.
    const PART: usize = 1 << 30;
    let n = if data.len() <= PART {
        k::crypto_digest(bits, data, &mut dst).unwrap()
    } else {
        let mut state = [0u64; 8];
        let mut before = 0;
        while data.len() - before > PART {
            let part = &data[before..before + PART];
            assert!(k::crypto_digest_part(bits, &mut state, part, before as u64).unwrap());
            before += PART;
        }
        k::crypto_digest_last(bits, &mut state, &data[before..], before as u64, &mut dst).unwrap()
    };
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
