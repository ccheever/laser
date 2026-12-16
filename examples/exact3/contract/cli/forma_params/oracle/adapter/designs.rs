use crate::fp::Packet;

impl<'a> Designs<'a> {
    /// Read source and package designs.
    pub fn read(
        file: &'a str,
        text: Option<&str>,
        app: &'a AppParams,
        vocab: &exact_forma::Vocab,
    ) -> Self {
        Self::parsed(
            file,
            text.and_then(|s| exact_forma::parse(s).ok()),
            app,
            vocab,
        )
    }

    /// Accept a previously parsed design.
    pub fn parsed(
        file: &'a str,
        design: Option<exact_forma::Design>,
        app: &'a AppParams,
        vocab: &exact_forma::Vocab,
    ) -> Self {
        let mut parsed: Vec<_> = app
            .packages
            .iter()
            .map(|s| exact_forma::parse(&s.text).ok())
            .collect();
        let flags: Vec<_> = parsed.iter().map(|x| u8::from(x.is_some())).collect();
        let mut ids = vec![0; flags.len()];
        let n = cli_k::cli_designs_parsed(&flags, &mut ids).unwrap();
        let packages = ids[..usize::try_from(n).unwrap()]
            .iter()
            .map(|&id| {
                let i = id as usize;
                (&app.packages[i], parsed[i].take().unwrap())
            })
            .collect();
        let roles = vocab
            .roles
            .iter()
            .map(|r| {
                let mut buf = vec![0; r.name.len() + 7];
                let n = cli_k::cli_designs_read(r.system, r.name.as_bytes(), &mut buf).unwrap();
                buf.truncate(n.try_into().unwrap());
                String::from_utf8(buf).unwrap()
            })
            .collect();
        Self {
            file,
            app: design,
            packages,
            app_params: app,
            roles,
            lines: Default::default(),
            names: Default::default(),
        }
    }

    /// Borrow the first setting for this parameter.
    pub fn set(&self, p: &ParamToken) -> Option<&exact_forma::Token> {
        let mut b = Packet::pack(self);
        let id = b.param(p);
        let i = cli_k::cli_fp_setting(&b.0, id).unwrap();
        self.app.as_ref()?.params.get(i as usize)
    }

    /// Borrow the canonical role name.
    pub fn role(&self, key: &str) -> Option<&str> {
        let b = Packet::pack(self);
        let i = cli_k::cli_fp_role(&b.0, key.as_bytes()).unwrap();
        self.roles.get(i as usize).map(String::as_str)
    }

    /// Test for a named reference.
    pub fn reference(&self, text: &str) -> bool {
        let mut b = Packet::pack(self);
        let id = b.string(text);
        cli_k::cli_fp_reference(&b.0, id).unwrap()
    }

    fn answer(&self, p: &ParamToken, op: u32, count: usize) -> Vec<u8> {
        let mut b = Packet::pack(self);
        let id = b.param(p);
        let mut out = vec![0; 512];
        loop {
            let n =
                cli_k::cli_fp_answer(&b.0, id, op, count.try_into().unwrap(), &mut out).unwrap();
            if n != -1 {
                out.truncate(n.try_into().unwrap());
                return out;
            }
            assert!(out.len() < u32::MAX as usize);
            out.resize((out.len().saturating_mul(2)).min(u32::MAX as usize), 0);
        }
    }

    /// Find the winning name on one side of a tuple.
    pub fn walk(&self, p: &ParamToken, tuple: usize, dark: bool) -> Step {
        let mut b = Packet::pack(self);
        let id = b.param(p);
        let mut tag = [0];
        let mut bytes = vec![0; b.0.len()];
        let n = cli_k::cli_fp_step(&b.0, id, tuple as u64, dark, &mut tag, &mut bytes).unwrap();
        bytes.truncate(usize::try_from(n).unwrap());
        let name = String::from_utf8(bytes).unwrap();
        let level = [
            "default",
            "app-param",
            "app-token",
            "package",
            "base",
            "role",
        ][tag[0] as usize];
        Step { level, name }
    }
    /// Return the source chain.
    pub fn levels(&self, p: &ParamToken) -> Option<Value> {
        serde_json::from_slice(&self.answer(p, 2, 0)).unwrap()
    }
    /// Return a compact description.
    pub fn reaches(&self, p: &ParamToken) -> Option<Value> {
        serde_json::from_slice(&self.answer(p, 1, 0)).unwrap()
    }
    /// Add tuple annotations while retaining other fields.
    pub fn annotate(&self, p: &ParamToken, out: &mut Value) {
        let mut fields: Value = serde_json::from_slice(&self.answer(
            p,
            0,
            out["tuples"].as_array().map_or(0, Vec::len),
        ))
        .unwrap();
        if let Some(rows) = out["tuples"].as_array_mut() {
            for (row, new) in rows
                .iter_mut()
                .zip(fields["tuples"].as_array_mut().unwrap())
            {
                row["level"] = new["level"].take();
                row["name"] = new["name"].take();
            }
        }
        out["levels"] = fields["levels"].take();
    }
}
/// Test for one bare name.
pub fn bare(text: &str) -> bool {
    cli_k::cli_bare(text.as_bytes()).unwrap()
}
