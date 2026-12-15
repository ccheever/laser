//! The vector transports a K-authored immutable prefix.
use laser_style as k;

/// Ordered fallback attempts.
#[derive(Clone, PartialEq)]
pub struct PositionTryFallbacks(Vec<u8>);

impl std::fmt::Debug for PositionTryFallbacks {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut bytes = vec![0; 128];
        let count = loop {
            let length =
                k::ks_position_try_fallbacks_debug(&self.0, fmt.alternate(), &mut bytes).unwrap();
            if length >= 0 {
                break length as usize;
            }
            if length == -1 {
                return Err(std::fmt::Error);
            }
            bytes.resize((-2 - length) as usize, 0);
        };
        fmt.write_str(std::str::from_utf8(&bytes[..count]).unwrap())
    }
}

impl Default for PositionTryFallbacks {
    fn default() -> Self {
        Self(vec![
            0;
            k::ks_position_try_fallbacks_default().unwrap() as usize
        ])
    }
}

impl PositionTryFallbacks {
    /// Parse a CSS fallback list.
    pub fn parse(css: &str) -> Option<Self> {
        let mut bytes = vec![0; css.len()];
        let len = k::ks_position_try_fallbacks_parse(css.as_bytes(), &mut bytes).unwrap();
        if len == -1 {
            return None;
        }
        bytes.truncate(usize::try_from(len).unwrap());
        Some(Self(bytes))
    }

    /// Canonical CSS.
    pub fn css(&self) -> String {
        let mut dst = vec![0; 64];
        let mut n = k::ks_position_try_fallbacks_css(&self.0, &mut dst).unwrap();
        if n < -1 {
            dst.resize((-2 - n) as usize, 0);
            n = k::ks_position_try_fallbacks_css(&self.0, &mut dst).unwrap();
        }
        dst.truncate(usize::try_from(n).unwrap());
        String::from_utf8(dst).unwrap()
    }
}

/// Packed, checked permutation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockTactic([u8; 4]);

impl Default for BlockTactic {
    fn default() -> Self {
        Self(
            k::ks_block_tactic_sides(k::ks_block_tactic_default().unwrap())
                .unwrap()
                .to_le_bytes(),
        )
    }
}

impl BlockTactic {
    /// Validate four side indices.
    pub fn from_sides(sides: [u8; 4]) -> Option<Self> {
        let v = k::ks_block_tactic_from_sides(u32::from_le_bytes(sides)).unwrap();
        (v != u32::MAX).then(|| Self(k::ks_block_tactic_sides(v).unwrap().to_le_bytes()))
    }

    /// Transport the four bytes in public order.
    pub const fn sides(self) -> [u8; 4] {
        self.0
    }
}
