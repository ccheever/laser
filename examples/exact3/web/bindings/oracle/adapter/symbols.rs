        // One immutable compiler response per overlay. All JSON fields,
        // definition indices and call-site decisions belong to K.
        let symbols = self.symbols.get_or_init(|| {
            let mut session = contract::CompileSession::new();
            session.set_contract_overlays(self.text.iter()
                .map(|(&p, &s)| (p.to_path_buf(), s.to_owned())).collect::<Vec<_>>());
            session.symbols_json(self.entry, None).ok()
        }).as_ref()?;
        let mut text = vec![0; symbols.len()];
        let mut dst = [0; 3];
        let n = crate::web_k::web_bindings_symbol(
            symbols.as_bytes(), file.to_str()?.as_bytes(), line, col, &mut text, &mut dst,
        ).unwrap();
        let start = dst[0] as usize;
        let file = Path::new(std::str::from_utf8(&text[start..start + usize::try_from(n).ok()?]).ok()?);
        self.file(file)?.functions.get(&(dst[1], dst[2])).copied()
    }
}
