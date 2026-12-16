impl Resources<'_> {
    fn object(&self, key: (u32, u32)) -> &Object {
        let resolved = gm_objects::gm_object_resolve(
            &self.staged.keys, &self.staged.marks, &self.live.keys, &self.live.marks, pair(key),
        ).unwrap();
        let at = resolved as u32 as usize;
        let table = match resolved >> 32 {
            0 => self.live,
            1 => self.staged,
            _ => unreachable!("validated resource"),
        };
        table.handles[at].as_ref().expect("occupied resource")
    }
}
