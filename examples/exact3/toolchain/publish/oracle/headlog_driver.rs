impl Ledger {
    fn xtc_recorded(&self, key: &str) -> Option<&ReleaseHead> {
        let mut cursor = [0; 2];
        let count = self.heads.len() as u64;
        assert!(crate::xtc::xtc_publish_lookup(count, true, &[], key.as_bytes(), &mut cursor).unwrap());
        while cursor[0] != 0 {
            let commit = &self.heads[cursor[0] as usize - 1].commit;
            assert!(crate::xtc::xtc_publish_lookup(
                count, false, commit.as_bytes(), key.as_bytes(), &mut cursor,
            ).unwrap());
        }
        cursor[1].checked_sub(1).map(|i| &self.heads[i as usize])
    }

    fn xtc_extend(&mut self, head: &[u8]) {
        let start = self.bytes.len();
        let n = crate::xtc::xtc_publish_frame(head, &mut []).unwrap();
        self.bytes.resize(start + n as usize, 0);
        assert_eq!(crate::xtc::xtc_publish_frame(head, &mut self.bytes[start..]).unwrap(), n);
    }
}
