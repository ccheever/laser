pub use ce_windows::NAV_SNAPSHOT_SCHEMA;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavSnapshot {
    pub schema_version: u32,
    pub plan_route_digest: u64,
    pub auth_epoch: u64,
    pub router: exact_route::Router,
}

impl NavSnapshot {
    pub fn route_table_digest(p: &Plan) -> u64 {
        let f = Fields::plan(p);
        k::ce_nav_snapshot_route_table_digest(&f.rows, &f.text).unwrap()
    }
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        let f = Fields::snapshot(self);
        let mut bytes = vec![0; 4 + 8 * f.rows.len() + f.text.len()];
        let n = k::ce_nav_snapshot_encode(&f.rows, &f.text, &mut bytes).unwrap();
        if n >> 32 != 0 {
            return Err("nav snapshot overflow".into());
        }
        bytes.truncate(n as usize);
        Ok(bytes)
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        let mut rows = vec![0; bytes.len() / 4];
        let n = k::ce_nav_snapshot_decode(bytes, &mut rows).unwrap();
        match n >> 32 {
            0 => (),
            3 => return Err("invalid nav snapshot magic".into()),
            4 => return Err("truncated nav snapshot".into()),
            5 => return Err("invalid utf-8 in nav snapshot".into()),
            6 => return Err("trailing bytes in nav snapshot".into()),
            _ => return Err("nav snapshot overflow".into()),
        }
        let mut fields = rows[..n as usize].iter().copied();
        let mut read = || fields.next().unwrap();
        let text = |span: u64| {
            let at = span as u32 as usize;
            String::from_utf8(bytes[at..at + (span >> 32) as usize].to_vec()).unwrap()
        };
        let schema_version = read() as u32;
        let plan_route_digest = read();
        let auth_epoch = read();
        let tab = text(read());
        let next = read();
        let tabs = (0..read())
            .map(|_| {
                let name = text(read());
                let stack = (0..read())
                    .map(|_| exact_route::Entry {
                        id: read(),
                        name: text(read()),
                        url: text(read()),
                        tab: text(read()),
                        fragment: text(read()),
                        params: (0..read()).map(|_| (text(read()), text(read()))).collect(),
                    })
                    .collect();
                exact_route::Tab { name, stack }
            })
            .collect();
        Ok(Self {
            schema_version,
            plan_route_digest,
            auth_epoch,
            router: exact_route::Router { tab, next, tabs },
        })
    }
}

// The exact-route snapshot uses a JSON request ABI. Only the boundary
// conversion lives here. Projection and validation run inside route_run.
fn route(request: Value) -> Value {
    let input = serde_json::to_vec(&request).unwrap();
    let mut size = 1024 + input.len() * 24;
    loop {
        let mut dst = vec![0; size];
        let mut workspace = vec![0; size];
        let n = ce_windows::route::route_run(&input, &mut dst, &mut workspace).unwrap();
        if n != 0 {
            return serde_json::from_slice(&dst[..n as usize]).unwrap();
        }
        size *= 2;
    }
}
