//! Zero-dependency pure-Rust BLAKE3-256 implementation (per the official BLAKE3 spec) for
//! Sunfish content-addressed keys and blob digests (`LLP 0011.000 §7`).

const IV: [u32; 8] = [
    0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A, 0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19,
];

const MSG_PERM: [usize; 16] = [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8];

const CHUNK_START: u32 = 1 << 0;
const CHUNK_END: u32 = 1 << 1;
const PARENT: u32 = 1 << 2;
const ROOT: u32 = 1 << 3;

#[inline]
fn g(s: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize, mx: u32, my: u32) {
    s[a] = s[a].wrapping_add(s[b]).wrapping_add(mx);
    s[d] = (s[d] ^ s[a]).rotate_right(16);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] = (s[b] ^ s[c]).rotate_right(12);
    s[a] = s[a].wrapping_add(s[b]).wrapping_add(my);
    s[d] = (s[d] ^ s[a]).rotate_right(8);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] = (s[b] ^ s[c]).rotate_right(7);
}

fn round(s: &mut [u32; 16], m: &[u32; 16]) {
    g(s, 0, 4, 8, 12, m[0], m[1]);
    g(s, 1, 5, 9, 13, m[2], m[3]);
    g(s, 2, 6, 10, 14, m[4], m[5]);
    g(s, 3, 7, 11, 15, m[6], m[7]);
    g(s, 0, 5, 10, 15, m[8], m[9]);
    g(s, 1, 6, 11, 12, m[10], m[11]);
    g(s, 2, 7, 8, 13, m[12], m[13]);
    g(s, 3, 4, 9, 14, m[14], m[15]);
}

fn permute(m: &mut [u32; 16]) {
    let prev = *m;
    for i in 0..16 {
        m[i] = prev[MSG_PERM[i]];
    }
}

fn compress(
    cv: &[u32; 8],
    block_words: &[u32; 16],
    counter: u64,
    block_len: u32,
    flags: u32,
) -> [u32; 16] {
    let mut state = [
        cv[0],
        cv[1],
        cv[2],
        cv[3],
        cv[4],
        cv[5],
        cv[6],
        cv[7],
        IV[0],
        IV[1],
        IV[2],
        IV[3],
        counter as u32,
        (counter >> 32) as u32,
        block_len,
        flags,
    ];
    let mut m = *block_words;
    for r in 0..7 {
        round(&mut state, &m);
        if r < 6 {
            permute(&mut m);
        }
    }
    for i in 0..8 {
        state[i] ^= state[i + 8];
        state[i + 8] ^= cv[i];
    }
    state
}

fn first_8(s: [u32; 16]) -> [u32; 8] {
    [s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]
}

fn words_from_le_bytes(block: &[u8; 64]) -> [u32; 16] {
    let mut w = [0u32; 16];
    for i in 0..16 {
        w[i] = u32::from_le_bytes([
            block[4 * i],
            block[4 * i + 1],
            block[4 * i + 2],
            block[4 * i + 3],
        ]);
    }
    w
}

struct Output {
    input_cv: [u32; 8],
    block_words: [u32; 16],
    counter: u64,
    block_len: u32,
    flags: u32,
}

impl Output {
    fn chaining_value(&self) -> [u32; 8] {
        first_8(compress(
            &self.input_cv,
            &self.block_words,
            self.counter,
            self.block_len,
            self.flags,
        ))
    }

    fn root_hash(&self) -> [u8; 32] {
        let words = compress(
            &self.input_cv,
            &self.block_words,
            0,
            self.block_len,
            self.flags | ROOT,
        );
        let mut out = [0u8; 32];
        for i in 0..8 {
            out[4 * i..4 * i + 4].copy_from_slice(&words[i].to_le_bytes());
        }
        out
    }
}

fn parent_output(left: [u32; 8], right: [u32; 8]) -> Output {
    let mut bw = [0u32; 16];
    bw[..8].copy_from_slice(&left);
    bw[8..].copy_from_slice(&right);
    Output {
        input_cv: IV,
        block_words: bw,
        counter: 0,
        block_len: 64,
        flags: PARENT,
    }
}

fn chunk_output(chunk: &[u8], chunk_counter: u64) -> Output {
    let mut cv = IV;
    let mut pos = 0usize;
    let mut blocks = 0u32;
    while chunk.len().saturating_sub(pos) > 64 {
        let mut block = [0u8; 64];
        block.copy_from_slice(&chunk[pos..pos + 64]);
        let bw = words_from_le_bytes(&block);
        let f = if blocks == 0 { CHUNK_START } else { 0 };
        cv = first_8(compress(&cv, &bw, chunk_counter, 64, f));
        pos += 64;
        blocks += 1;
    }
    let rem = &chunk[pos..];
    let mut block = [0u8; 64];
    block[..rem.len()].copy_from_slice(rem);
    let bw = words_from_le_bytes(&block);
    let f = (if blocks == 0 { CHUNK_START } else { 0 }) | CHUNK_END;
    Output {
        input_cv: cv,
        block_words: bw,
        counter: chunk_counter,
        block_len: rem.len() as u32,
        flags: f,
    }
}

/// Compute standard 32-byte BLAKE3 hash of `input`.
pub fn blake3_hash(input: &[u8]) -> [u8; 32] {
    if input.len() <= 1024 {
        return chunk_output(input, 0).root_hash();
    }
    let mut stack: Vec<[u32; 8]> = Vec::new();
    let mut total_chunks = 0u64;
    let mut pos = 0usize;
    while input.len() - pos > 1024 {
        let out = chunk_output(&input[pos..pos + 1024], total_chunks);
        let mut cv = out.chaining_value();
        total_chunks += 1;
        let mut t = total_chunks;
        while t & 1 == 0 {
            let left = stack.pop().unwrap();
            cv = parent_output(left, cv).chaining_value();
            t >>= 1;
        }
        stack.push(cv);
        pos += 1024;
    }
    let mut out = chunk_output(&input[pos..], total_chunks);
    while let Some(left) = stack.pop() {
        out = parent_output(left, out.chaining_value());
    }
    out.root_hash()
}

pub fn blake3_hex(input: &[u8]) -> String {
    let bytes = blake3_hash(input);
    let mut s = String::with_capacity(64);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(s, "{b:02x}");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_official_blake3_empty_and_abc_vectors() {
        // Official BLAKE3 test vectors:
        assert_eq!(
            blake3_hex(b""),
            "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
        );
        assert_eq!(
            blake3_hex(b"abc"),
            "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85"
        );
    }
}
