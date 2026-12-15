impl Description {
    pub(super) fn content_encoding(&self, keep_names: bool) -> Vec<u8> {
        let p = Projection::from_description(self);
        let header = crate::content_k::GcAuthoringDescription {
            format: self.format,
            hz: self.hz,
            chance: self.chance,
        };
        let words = p.lists.len()
            + p.columns.len()
            + p.tools.len()
            + p.nodes.len()
            + p.members.len()
            + p.names.len()
            + p.assets.len();
        let mut dst = vec![0; 36 + words * 8 + p.text.len()];
        let n = crate::content_k::gc_authoring_description_unchecked(
            header, &p.lists, &p.columns, &p.tools, &p.nodes, &p.members, &p.names, &p.assets,
            &p.text, keep_names, &mut dst,
        )
        .unwrap();
        assert_ne!(n, 0);
        dst.truncate(n as usize);
        dst
    }
}
