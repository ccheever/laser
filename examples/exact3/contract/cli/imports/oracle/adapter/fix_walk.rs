    fn reached_with_fixes(&self, reached: usize) -> (Vec<u8>, Vec<u8>) {
        let word=|n:usize| u32::try_from(n).unwrap();
        let mut ends=Vec::new();
        let mut edges=Vec::new();
        for unit in &self.units {
            edges.extend(unit.loads().map(word));
            ends.push(word(edges.len()));
        }
        let app:Vec<_>=self.sources.origins.iter().map(|o|u8::from(*o==Origin::App)).collect();
        let mut paths=Vec::new();
        let mut fixes=Vec::new();
        let mut added=Vec::new();
        for fix in &self.fixes {
            paths.extend_from_slice(fix.path.as_os_str().as_encoded_bytes());
            added.extend(fix.brings.iter().copied().map(word));
            fixes.extend([word(fix.unit),word(fix.lines.len()),word(paths.len()),word(added.len())]);
        }
        let mut seen=vec![0;ends.len()];
        let mut write=vec![0;self.fixes.len()];
        let n=cli_k::fix_walk::cli_reached_with_fixes(word(reached),self.app_root.as_os_str().as_encoded_bytes(),
            &app,&ends,&edges,&paths,&fixes,&added,&mut seen,&mut write).unwrap();
        assert!(n>=0,"invalid loader graph or storage exhaustion ({n})");
        (seen,write)
    }
