include!(concat!(env!("S"), "/abi/mcp.rs"));
type State = [u64; 12];

fn state(dev: bool) -> State {
    let mut st = [0; 12];
    assert!(ffi::mcp_init(&mut st, dev).unwrap());
    st
}
fn budget(st: &mut State, b: SessionBudget) {
    assert!(ffi::mcp_budget(
        st,
        &[
            b.max_calls,
            b.max_commits,
            b.max_total_changed_rows,
            b.max_total_changed_fields
        ]
    )
    .unwrap())
}
fn usage(st: &State) -> SessionBudgetUsage {
    SessionBudgetUsage {
        calls: st[4],
        commits: st[5],
        changed_rows: st[6],
        changed_fields: st[7],
    }
}
impl Default for SessionBudget {
    fn default() -> Self {
        limits(&state(false))
    }
}
fn limits(st: &State) -> SessionBudget {
    SessionBudget {
        max_calls: st[0],
        max_commits: st[1],
        max_total_changed_rows: st[2],
        max_total_changed_fields: st[3],
    }
}

fn lend(mut f: impl FnMut(&mut [u8]) -> u32) -> Vec<u8> {
    let mut dst = vec![0; 512];
    loop {
        let n = f(&mut dst) as usize;
        if n <= dst.len() {
            dst.truncate(n);
            return dst;
        }
        dst.resize(n.max(dst.len() * 2), 0);
    }
}

fn trace(row: Value) {
    if let Some(path) = std::env::var_os("MCP_TRACE") {
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)
            .unwrap();
        writeln!(f, "{}", row).unwrap()
    }
}
fn reply(req: &[u8], tag: u32, payload: &[u8]) -> Option<String> {
    let buf = lend(|dst| ffi::mcp_reply(req, tag, payload, dst).unwrap());
    (!buf.is_empty()).then(|| String::from_utf8(buf).unwrap())
}

trait Driver {
    fn logs(&self) -> (Value, Value) {
        (Value::Null, Value::Null)
    }
    fn parts(&self) -> (&State, &str);
    fn effect(&mut self, op: u32, v: Value) -> Value;
    fn publish(&mut self, tag: u32, audit: &[&[u8]]);

    fn frame(&mut self, line: &[u8], stream: bool) -> Option<String> {
        // Bound the slice before crossing the u32 ABI, including handle_line
        // calls with a Rust string longer than u32::MAX. K decides whether
        // this is an oversize refusal using the same prefix as serve_stdio.
        let line = &line[..line.len().min(MAX_FRAME_BYTES + 2)];
        let len = ffi::mcp_frame(line, stream).unwrap();
        if len == 65537 {
            return None;
        }
        if len > 65537 {
            let (tag, msg) = ffi::mcp_frame_error(len, &mut [])
                .map(|r| ((r >> 32) as u32, r as u32))
                .unwrap();
            let mut buf = vec![0; msg as usize];
            ffi::mcp_frame_error(len, &mut buf).unwrap();
            return reply(b" {}", tag, &buf);
        }
        let src = &line[..len as usize];
        let mut tape = vec![0; src.len()];
        let mut req = vec![0; src.len() * 4 + 32];
        req[0] = 32;
        let n = ffi::base_json(src, &mut tape, &mut req[1..]).unwrap();
        if n < 0 {
            let buf = lend(|dst| ffi::mcp_parse_error(src, dst).unwrap());
            return reply(b" {}", 8, &buf);
        }
        req.truncate(1 + n as usize);
        let raw = std::str::from_utf8(&req).unwrap();
        let mut events = Vec::new();
        loop {
            let (st, cfg) = self.parts();
            let packet = format!(
                " [{raw_trim},{events},{cfg}]",
                raw_trim = &raw[1..],
                events = Value::Array(events.clone())
            );
            let mut tag = 0;
            let bytes = lend(|dst| {
                let r = ffi::mcp_step(packet.as_bytes(), st, dst).unwrap();
                tag = (r >> 32) as u32;
                r as u32
            });
            if std::env::var_os("MCP_TRACE").is_some() {
                trace(json!([
                    "step",
                    packet,
                    st,
                    tag,
                    std::str::from_utf8(&bytes).unwrap()
                ]));
            }
            let op = tag & 31;
            if (10..20).contains(&op) {
                let input = serde_json::from_slice(&bytes).unwrap_or_else(|e| {
                    panic!("effect {op} {e}: {}", String::from_utf8_lossy(&bytes))
                });
                events.push(self.effect(op, input));
                continue;
            }
            let mut parts = bytes.split(|&c| c == 10);
            let payload = parts.next().unwrap();
            self.publish(tag, &parts.collect::<Vec<_>>());
            let result = reply(&req, tag, payload);
            if !stream && std::env::var_os("MCP_TRACE").is_some() {
                let (a, b) = self.logs();
                trace(json!([
                    std::thread::current().name(),
                    std::str::from_utf8(src).unwrap(),
                    result,
                    &self.parts().0[4..9],
                    a,
                    b
                ]));
            }
            return result;
        }
    }
    fn serve<R: BufRead, W: Write>(&mut self, mut reader: R, mut writer: W) -> io::Result<()> {
        let mut buf = Vec::new();
        loop {
            buf.clear();
            if reader
                .by_ref()
                .take((MAX_FRAME_BYTES + 2) as u64)
                .read_until(b'\n', &mut buf)?
                == 0
            {
                return Ok(());
            }
            if ffi::mcp_frame(&buf, true).unwrap() == 65540 {
                reader.skip_until(b'\n')?;
            }
            let result = self.frame(&buf, true);
            if std::env::var_os("MCP_TRACE").is_some() {
                trace(json!(["stream", std::thread::current().name(), result]));
            }
            if let Some(s) = result {
                writeln!(writer, "{s}")?;
                writer.flush()?;
            }
        }
    }
}
