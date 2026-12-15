    pub fn route_table_digest(plan: &Plan) -> u64 {
        let loan = Fields::plan(plan);
        ce_bindings::ce_nav_snapshot_route_table_digest(&loan.rows, &loan.text).unwrap()
    }

    pub fn encode(&self) -> Result<Vec<u8>, String> {
        let loan = Fields::snapshot(self);
        let mut out = vec![0; 4 + loan.text.len() + 8 * loan.rows.len()];
        let n = ce_bindings::ce_nav_snapshot_encode(&loan.rows, &loan.text, &mut out).unwrap();
        if n >> 32 != 0 {
            return Err("nav snapshot overflow".into());
        }
        out.truncate(n as usize);
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        // Each field consumes at least four bytes even for an empty string.
        let mut words = vec![0; bytes.len() / 4];
        let n = ce_bindings::ce_nav_snapshot_decode(bytes, &mut words).unwrap();
        match n >> 32 {
            0 => {}
            3 => return Err("invalid nav snapshot magic".into()),
            4 => return Err("truncated nav snapshot".into()),
            5 => return Err("invalid utf-8 in nav snapshot".into()),
            6 => return Err("trailing bytes in nav snapshot".into()),
            _ => return Err("nav snapshot overflow".into()),
        }
        let mut rows = words[..n as usize].iter().copied();
        let string = |span: u64| {
            let start = span as u32 as usize;
            let len = (span >> 32) as usize;
            std::str::from_utf8(&bytes[start..start+len]).unwrap().to_owned()
        };
        let schema_version = rows.next().unwrap() as u32;
        let plan_route_digest = rows.next().unwrap();
        let auth_epoch = rows.next().unwrap();
        let tab = string(rows.next().unwrap());
        let next = rows.next().unwrap();
        let mut tabs = Vec::new();
        for _ in 0..rows.next().unwrap() {
            let name = string(rows.next().unwrap());
            let mut stack = Vec::new();
            for _ in 0..rows.next().unwrap() {
                let id = rows.next().unwrap();
                let name = string(rows.next().unwrap());
                let url = string(rows.next().unwrap());
                let tab = string(rows.next().unwrap());
                let fragment = string(rows.next().unwrap());
                let mut params = exact_route::Params::new();
                for _ in 0..rows.next().unwrap() {
                    params.insert(string(rows.next().unwrap()), string(rows.next().unwrap()));
                }
                stack.push(exact_route::Entry { id, name, url, tab, params, fragment });
            }
            tabs.push(exact_route::Tab { name, stack });
        }
        assert!(rows.next().is_none());
        Ok(Self { schema_version, plan_route_digest, auth_epoch,
            router: exact_route::Router { tab, tabs, next } })
    }
