    /// Populated table IDs.
    pub fn populated_tables_mask(&self) -> u128 {
        let (words, _) = crate::codec_k::masks(self);
        u128::from(words[0]) | (u128::from(words[1]) << 64)
    }
    /// Whether this plan uses components or typed route tables.
    pub fn uses_components_format(&self) -> bool {
        crate::codec_k::masks(self).0[2] != 0
    }
    /// Whether this plan uses frames.
    pub fn uses_frames_format(&self) -> bool {
        crate::codec_k::masks(self).0[3] != 0
    }
    /// Optional table identifiers and digests in ID order.
    pub fn optional_table_digests(&self) -> Vec<(&'static str, u64)> {
        let (_, pairs) = crate::codec_k::masks(self);
        pairs.chunks_exact(9).map(|p| {
            (table_id::name(p[0]), u64::from_le_bytes(p[1..].try_into().unwrap()))
        }).collect()
    }
    /// Canonical encoding.
    pub fn encode(&self) -> Vec<u8> {
        crate::codec_k::image(self, false).0
    }
    /// Structure with design values removed.
    pub fn structure(&self) -> Vec<u8> {
        self.structure_parts().0
    }
    pub(super) fn structure_parts(&self) -> (Vec<u8>, Vec<bool>) {
        crate::codec_k::image(self, true)
    }
