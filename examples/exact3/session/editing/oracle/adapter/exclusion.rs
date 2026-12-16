impl Compiled<'_> {
    pub(super) fn excludes_id(&self, path: &Path, head: Span, id: &str, slots: &IdSlots) -> bool {
        let (words, bytes) = edit_views(self.plan);
        let sites = edit_sites(self, path, head);
        let derives = edit_derives(self.plan);
        let mut heap = vec![0; 128];
        let mut view = vec![0; 32];
        let mut cursor = 0;
        let mut value: Option<&[u8]> = None;
        loop {
            let code = k::ses_edit_excludes(
                &words,
                &derives,
                &sites,
                &bytes,
                id.as_bytes(),
                &slots.text,
                &slots.rows,
                cursor,
                value.is_some(),
                value.unwrap_or_default(),
                &mut view,
            )
            .unwrap();
            match code {
                -2 => {
                    assert!(view.len() < u32::MAX as usize);
                    view.resize(view.len().saturating_mul(2).min(u32::MAX as usize), 0);
                }
                0 => return false,
                1 => return true,
                2.. => {
                    cursor = code.try_into().unwrap();
                    let node = sites[(cursor as usize - 2) * 2];
                    value = edit_static_id(&words, &bytes, node, u32::MAX, &mut heap);
                }
                _ => unreachable!(),
            }
        }
    }
}
