    fn remove(&mut self, attr:&Attr) -> Result<(),SyntaxError> {
        let end=self.file.names.extents.get(&attr.span)
            .ok_or_else(||manual(attr.span,"move this declaration onto its element"))?;
        let mut stack=vec![0;16];
        let mut pair=[0;2];
        loop {
            match cli_k::styles::cli_edits_remove(self.source.as_bytes(),self.range(attr.span).start.try_into().unwrap(),
                self.range(*end).end.try_into().unwrap(),&mut stack,&mut pair).unwrap() {
                0 => {
                    self.edits.push((pair[0] as usize..pair[1] as usize,String::new()));
                    return Ok(());
                }
                1 => return Err(manual(attr.span,"move the comment outside the declaration before inlining its value")),
                -1 => stack.resize((stack.len()*2).min(u32::MAX as usize),0),
                e => panic!("invalid declaration range {e}"),
            }
        }
    }
