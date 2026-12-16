fn edit_name_kind(expr: &Expr, id: &str) -> i64 {
    let mut image = Vec::new();
    name_expr(expr, &mut image);
    let result = k::ses_edit_may_name(&image, id.as_bytes()).unwrap();
    assert!(result >= 0);
    result
}

fn may_name(expr: &Expr, id: &str) -> bool {
    edit_name_kind(expr, id) != 0
}

impl Targets {
    fn read(&mut self, path: &Path, file: &File, id: &str) {
        for (span, attr) in test_ids(file) {
            let target = || Target {
                path: path.into(),
                head: span,
                at: attr.span,
                component: None,
                argument: None,
            };
            match edit_name_kind(&attr.value, id) {
                1 => self.literal.push(target()),
                2 => self.computed.push(target()),
                _ => (),
            }
        }
    }

    fn only(self, id: &str, name: impl Fn(&Path) -> String) -> Result<Target, Refusal> {
        self.select(id, name, false)
    }

    fn select(
        self,
        id: &str,
        name: impl Fn(&Path) -> String,
        recorded: bool,
    ) -> Result<Target, Refusal> {
        let mut kinds = vec![1; self.literal.len()];
        kinds.resize(kinds.len() + self.computed.len(), 0);
        let mut rows: Vec<_> = self.literal.into_iter().chain(self.computed).collect();
        let mut requests = vec![0; kinds.len()];
        let result = if recorded {
            k::ses_edit_recorded(&kinds, &mut requests)
        } else {
            k::ses_edit_pick(&kinds, &mut requests)
        }
        .unwrap();
        if result > 0 {
            return Ok(rows.swap_remove(result as usize - 1));
        }
        let mut sites = Vec::new();
        for index in requests.into_iter().take_while(|&i| i != 0) {
            let site = &rows[index as usize - 1];
            let public = name(&site.path);
            sites.extend(site.at.line.to_le_bytes());
            sites.extend(site.at.col.to_le_bytes());
            sites.extend(u32::try_from(public.len()).unwrap().to_le_bytes());
            sites.extend(public.as_bytes());
        }
        let mut dst = vec![0; 128];
        loop {
            let n = k::ses_edit_explain(result, id.as_bytes(), &sites, &mut dst).unwrap();
            if n == -1 {
                assert!(dst.len() < u32::MAX as usize);
                dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize), 0);
                continue;
            }
            dst.truncate(n.try_into().unwrap());
            return Err(Refusal::Target(String::from_utf8(dst).unwrap()));
        }
    }
}
