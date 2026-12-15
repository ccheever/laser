mod k;
#[cfg(test)]
mod tests;
unsafe extern "C" {
    fn getentropy(buf: *mut u8, len: usize) -> std::ffi::c_int;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HashAlg {
    Sha256,
    Sha384,
    Sha512,
}
impl HashAlg {
    fn bits(self) -> u32 {
        [256, 384, 512][self as usize]
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CryptoError {
    InvalidKeyLength { expected: &'static str, got: usize },
    InvalidIvLength { expected: usize, got: usize },
    InvalidParameters { reason: String },
    OperationFailed { reason: String },
}
fn message(code: u32, got: usize, expected: usize, detail: &str) -> String {
    let mut buf = vec![0; detail.len() + 128];
    let n = k::sc_error(
        code,
        got as u64,
        expected as u64,
        detail.as_bytes(),
        &mut buf,
    )
    .unwrap();
    assert_ne!(n, u32::MAX);
    buf.truncate(n as usize);
    String::from_utf8(buf).unwrap()
}
impl std::fmt::Display for CryptoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use CryptoError::*;
        f.write_str(&match self {
            InvalidKeyLength { expected, got } => message(20, *got, 0, expected),
            InvalidIvLength { expected, got } => message(21, *got, *expected, ""),
            InvalidParameters { reason } => message(22, 0, 0, reason),
            OperationFailed { reason } => message(23, 0, 0, reason),
        })
    }
}
impl std::error::Error for CryptoError {}
fn status(code: u32, got: usize, aux: usize) -> Result<(), CryptoError> {
    use CryptoError::*;
    Err(match code {
        0 => return Ok(()),
        2 => InvalidKeyLength {
            expected: "16 (AES-128) or 32 (AES-256) bytes",
            got,
        },
        3 => InvalidIvLength {
            expected: 12,
            got: aux,
        },
        5 => InvalidKeyLength {
            expected: "non-empty HMAC key",
            got,
        },
        6..=8 => InvalidParameters {
            reason: message(code, got, aux, ""),
        },
        11 => InvalidKeyLength {
            expected: "valid 32-byte P-256 scalar",
            got,
        },
        _ => OperationFailed {
            reason: message(code, got, aux, ""),
        },
    })
}
pub fn aes_gcm_encrypt(
    key: &[u8],
    iv: &[u8],
    aad: &[u8],
    plaintext: &[u8],
) -> Result<Vec<u8>, CryptoError> {
    gcm(false, key, iv, aad, plaintext, WINDOW)
}
pub fn aes_gcm_decrypt(
    key: &[u8],
    iv: &[u8],
    aad: &[u8],
    ciphertext_and_tag: &[u8],
) -> Result<Vec<u8>, CryptoError> {
    gcm(true, key, iv, aad, ciphertext_and_tag, WINDOW)
}

// Multiple of all digest widths and the AES block size. Each individual
// borrow fits the portable ABI, even for a result larger than u32::MAX.
const WINDOW: usize = 192 * 4096;
fn gcm(
    opening: bool,
    key: &[u8],
    iv: &[u8],
    aad: &[u8],
    data: &[u8],
    window: usize,
) -> Result<Vec<u8>, CryptoError> {
    let size = if opening {
        data.len().saturating_sub(16)
    } else {
        data.len()
    };
    let mut dst = vec![0; if opening { size } else { size + 16 }];
    if size <= window {
        status(
            k::sc_gcm(opening, key, iv, aad, data, &mut dst).unwrap(),
            key.len(),
            iv.len(),
        )?;
        return Ok(dst);
    }
    let mut state = [0; 3];
    let mut at = 0;
    while size - at > window {
        let end = at + window;
        status(
            k::sc_gcm_part(
                opening,
                key,
                iv,
                aad,
                &data[at..end],
                false,
                &mut state,
                &mut dst[at..end],
            )
            .unwrap(),
            key.len(),
            iv.len(),
        )?;
        at = end;
    }
    status(
        k::sc_gcm_part(
            opening,
            key,
            iv,
            aad,
            &data[at..],
            true,
            &mut state,
            &mut dst[at..],
        )
        .unwrap(),
        key.len(),
        iv.len(),
    )?;
    Ok(dst)
}
pub fn hmac_sign(hash: HashAlg, key: &[u8], data: &[u8]) -> Result<Vec<u8>, CryptoError> {
    let mut dst = vec![0; k::sc_size(hash.bits()).unwrap() as usize];
    status(
        k::sc_hmac(hash.bits(), key, data, &mut dst).unwrap(),
        key.len(),
        0,
    )?;
    Ok(dst)
}
pub fn hmac_verify(
    hash: HashAlg,
    key: &[u8],
    data: &[u8],
    tag: &[u8],
) -> Result<bool, CryptoError> {
    let result = k::sc_verify(hash.bits(), key, data, tag).unwrap();
    if result == 1 {
        return Ok(false);
    }
    status(result, key.len(), 0)?;
    Ok(true)
}
fn derive(
    pbkdf: bool,
    hash: HashAlg,
    key: &[u8],
    salt: &[u8],
    info: &[u8],
    iterations: u32,
    n: usize,
) -> Result<Vec<u8>, CryptoError> {
    let call = |dst: &mut [u8]| {
        k::sc_derive(
            pbkdf,
            hash.bits(),
            key,
            salt,
            info,
            iterations,
            u64::try_from(n).unwrap(),
            dst,
        )
        .unwrap()
    };
    let mut dst = vec![];
    let mut result = call(&mut dst);
    if result == 99 && pbkdf && n > WINDOW && (n as u64) <= k::sc_pb_limit(hash.bits()).unwrap() {
        dst.resize(n, 0);
        for (i, chunk) in dst.chunks_mut(WINDOW).enumerate() {
            result = k::sc_derive_at(
                true,
                hash.bits(),
                key,
                salt,
                info,
                iterations,
                chunk.len() as u64,
                (i * WINDOW) as u64,
                chunk,
            )
            .unwrap();
            if result != 0 {
                break;
            }
        }
    } else if result == 99 && n <= WINDOW {
        dst.resize(n, 0);
        result = call(&mut dst);
    }
    status(result, n, hash.bits() as usize)?;
    Ok(dst)
}
pub fn hkdf_derive_bits(
    hash: HashAlg,
    ikm: &[u8],
    salt: &[u8],
    info: &[u8],
    output_bytes: usize,
) -> Result<Vec<u8>, CryptoError> {
    derive(false, hash, ikm, salt, info, 0, output_bytes)
}
pub fn pbkdf2_derive_bits(
    hash: HashAlg,
    password: &[u8],
    salt: &[u8],
    iterations: u32,
    output_bytes: usize,
) -> Result<Vec<u8>, CryptoError> {
    derive(true, hash, password, salt, b"", iterations, output_bytes)
}
#[derive(Clone)]
pub struct Ed25519SeedKeyPair {
    pair: [u8; 64],
}
impl std::fmt::Debug for Ed25519SeedKeyPair {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut dst = [0; 64];
        let n = k::sc_pair_debug(&self.pair, f.alternate(), &mut dst).unwrap();
        f.write_str(std::str::from_utf8(&dst[..n as usize]).unwrap())
    }
}
impl Ed25519SeedKeyPair {
    fn finish(seed: [u8; 32], ok: bool) -> Result<Self, CryptoError> {
        let mut pair = [0; 64];
        status(k::sc_pair_new(ok, &seed, &mut pair).unwrap(), 0, 0)?;
        Ok(Self { pair })
    }
    pub fn generate() -> Result<Self, CryptoError> {
        let mut seed = [0; 32];
        // SAFETY: the OS fills at most the 32 writable bytes in this live array.
        let ok = unsafe { getentropy(seed.as_mut_ptr(), seed.len()) == 0 };
        Self::finish(seed, ok)
    }
    pub fn from_seed(seed: [u8; 32]) -> Result<Self, CryptoError> {
        Self::finish(seed, true)
    }
    pub fn public_key_bytes(&self) -> &[u8; 32] {
        let span = k::sc_pair_public(&self.pair).unwrap();
        let start = usize::try_from(span >> 32).unwrap();
        let len = usize::try_from(span & 0xffff_ffff).unwrap();
        self.pair[start..start + len].try_into().unwrap()
    }
    pub fn sign(&self, message: &[u8]) -> Result<[u8; 64], CryptoError> {
        let mut dst = [0; 64];
        status(
            k::sc_pair_sign(&self.pair, message, &mut dst).unwrap(),
            0,
            0,
        )?;
        Ok(dst)
    }
}
pub fn ed25519_verify(public_key: &[u8], message: &[u8], sig: &[u8]) -> bool {
    k::sc_ed_verify(public_key, message, sig).unwrap()
}
pub fn ecdsa_p256_sign(private_scalar: &[u8], message: &[u8]) -> Result<[u8; 64], CryptoError> {
    let mut dst = [0; 64];
    status(
        k::sc_p_sign(private_scalar, message, &mut dst).unwrap(),
        private_scalar.len(),
        0,
    )?;
    Ok(dst)
}
pub fn ecdsa_p256_verify(public_key_sec1: &[u8], message: &[u8], signature_rs: &[u8]) -> bool {
    k::sc_p_verify(public_key_sec1, message, signature_rs).unwrap()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RsaVerifyScheme {
    PssSha256,
    Pkcs1v15Sha256,
}
pub fn rsa_verify_der(
    scheme: RsaVerifyScheme,
    public_key_der: &[u8],
    message: &[u8],
    sig: &[u8],
) -> bool {
    k::sc_rsa(
        scheme == RsaVerifyScheme::PssSha256,
        public_key_der,
        message,
        sig,
    )
    .unwrap()
}
