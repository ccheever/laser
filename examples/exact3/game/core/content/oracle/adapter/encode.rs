impl Description {
    pub(super) fn content_bytes(&self, keep_names: bool, export: bool) -> Vec<u8> {
        let mut p = Projection::from_description(self);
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
        let n = if export {
            let mut scratch = vec![0; dst.len()];
            dst.resize(dst.len() + 8, 0);
            crate::content_k::gc_content_build_export(
                header,
                &p.lists,
                &p.columns,
                &p.tools,
                &p.nodes,
                &p.members,
                &p.names,
                &mut p.assets,
                &p.text,
                &mut scratch,
                &mut dst,
            )
        } else {
            crate::content_k::gc_authoring_description_unchecked(
                header, &p.lists, &p.columns, &p.tools, &p.nodes, &p.members, &p.names, &p.assets,
                &p.text, keep_names, &mut dst,
            )
        }
        .unwrap();
        assert_ne!(n, 0);
        dst.truncate(n as usize);
        dst
    }
}
