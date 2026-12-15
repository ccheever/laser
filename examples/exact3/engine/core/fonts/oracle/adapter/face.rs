impl TextFace {
    pub(crate) fn wire_size(self, ink: u8) -> usize {
        core_k::core_face_wire_size(self.family.into(), self.slant, self.numeric, ink).unwrap()
            as usize
    }
    pub(crate) fn encode(self, ink: u8, dark: u32, into: &mut Vec<u8>) {
        let mut bytes = [0; 9];
        let count = core_k::core_face_encode(
            self.family.into(),
            self.slant,
            self.numeric,
            ink,
            dark,
            &mut bytes,
        )
        .unwrap();
        into.extend_from_slice(&bytes[..count as usize]);
    }
}
