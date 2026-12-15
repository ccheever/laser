impl fmt::Display for DescriptorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use DescriptorError::*;
        let tag = |v: Refusal| {
            let mut raw = vec![];
            crate::Wire::write(&v, &mut raw).unwrap();
            raw[0] as u32
        };
        let [code, a, b, c] = match *self {
            DuplicateSource(a) => [101, a, 0, 0],
            DuplicateCollection(a) => [102, a, 0, 0],
            DuplicateField(a, b) => [103, a, b, 0],
            MissingField(a, b) => [104, a, b, 0],
            NullableProjection(a, b) => [105, a, b, 0],
            ApartField(a, b) => [106, a, b, 0],
            ApartCount(a) => [107, a, 0, 0],
            EmptyPrimary(a) => [108, a, 0, 0],
            InvalidPrefix(a) => [109, a, 0, 0],
            UnknownCollection(a, b) => [110, a, b, 0],
            DuplicateOwner(a, b, c) => [111, a, b, c],
            MissingOwner(a) => [112, a, 0, 0],
            OwnershipChanged(a) => [113, a, 0, 0],
            OpenStore(a, b) => [114, a, tag(b), 0],
            PagedOwnershipChanged(a) => [115, a, 0, 0],
            PagedSourceOwnershipChanged(a) => [116, a, 0, 0],
            OpenSource(a, b) => [117, a, tag(b), 0],
        };
        let mut bytes = [0; 256];
        let n = ca_boundary::ffi::ca_format_schema(code, a, b, c, &mut bytes).unwrap();
        assert_ne!(n, 0);
        f.write_str(std::str::from_utf8(&bytes[..n as usize]).unwrap())
    }
}
