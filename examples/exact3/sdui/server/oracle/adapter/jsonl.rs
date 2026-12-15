use ss_bindings::ffi as line_ffi;
#[derive(Clone)]
pub struct JsonlCompiler {
    dir: Vec<u64>,
    pool: Vec<u8>,
    arena: Vec<u64>,
}
impl Default for JsonlCompiler {
    fn default() -> Self {
        let mut dir = vec![0; 1825];
        assert!(line_ffi::ss_jsonl_new(&mut dir).unwrap());
        Self {
            dir,
            pool: Vec::new(),
            arena: Vec::new(),
        }
    }
}
impl JsonlCompiler {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn degraded_calcs(&self) -> usize {
        line_ffi::ss_jsonl_counter(&self.dir, 0).unwrap() as usize
    }
    pub fn line_no(&self) -> usize {
        line_ffi::ss_jsonl_counter(&self.dir, 1).unwrap() as usize
    }
    pub fn version(&self) -> u32 {
        line_ffi::ss_jsonl_counter(&self.dir, 2).unwrap() as u32
    }
    pub fn feed_line(&mut self, line: &str) -> Result<Vec<StreamFrame>, WireError> {
        self.feed_line_checked(line).map_err(diag_to_wire_error)
    }
    pub fn feed_line_checked(&mut self, line: &str) -> Result<Vec<StreamFrame>, JsonlDiagnostic> {
        let mut plan = [0; 7];
        assert!(line_ffi::ss_jsonl_storage(line.as_bytes(), false, &self.dir, &mut plan).unwrap());
        let [pool, words, links, json, tape, limit, _] = plan.map(|n| n as usize);
        self.arena.resize(words, 0);
        self.pool.resize(pool, 0);
        let mut links = vec![0; links];
        let mut json = vec![0; json];
        let mut t = vec![0; tape];
        let mut tmp = vec![0; words];
        let mut dst = vec![0; limit];
        let mut sizes = [0; 2];
        let r = line_ffi::ss_jsonl_feed_line_checked(
            line.as_bytes(),
            &mut self.dir,
            &mut self.pool,
            &mut self.arena,
            &mut links,
            &mut json,
            &mut t,
            &mut tmp,
            &mut dst,
            &mut sizes,
        )
        .unwrap();
        if r != 0 {
            return Err(self.diagnostic(r, &t, &mut dst));
        }
        let mut pos = 0;
        Ok(sizes
            .into_iter()
            .filter(|n| *n != 0)
            .map(|n| {
                let start = pos;
                pos += n as usize;
                StreamFrame {
                    bytes: dst[start..pos].to_vec(),
                    degraded_calcs: self.degraded_calcs(),
                }
            })
            .collect())
    }
    fn diagnostic(&self, r: u64, _t: &[u64], _dst: &mut [u8]) -> JsonlDiagnostic {
        let mut spans = [0; 3];
        spans[2] = r as u32 as u64;
        let n = line_ffi::ss_diagnostic(r, _t, &self.dir, &self.arena, &self.pool, _dst, &mut spans)
            .unwrap() as usize;
        let text = |x: u64| {
            let i = x as u32 as usize;
            std::str::from_utf8(&self.pool[i..i + (x >> 32) as usize]).unwrap()
        };
        crate::diagnostics::describe(
            self.line_no(),
            spans[2] as u32,
            text(spans[0]),
            text(spans[1]),
            &_dst[..n],
        )
    }
    pub fn compile_document(jsonl: &str) -> Result<(Vec<StreamFrame>, usize), WireError> {
        let mut compiler = Self::new();
        let mut plan = [0; 7];
        assert!(
            line_ffi::ss_jsonl_storage(jsonl.as_bytes(), true, &compiler.dir, &mut plan).unwrap()
        );
        let [pool, words, links, json, tape, limit, frames] = plan.map(|n| n as usize);
        compiler.arena.resize(words, 0);
        compiler.pool.resize(pool, 0);
        let mut links = vec![0; links];
        let mut json = vec![0; json];
        let mut t = vec![0; tape];
        let mut tmp = vec![0; words];
        let mut dst = vec![0; limit];
        let mut offsets = vec![0; frames];
        let r = line_ffi::ss_jsonl_compile_document(
            jsonl.as_bytes(),
            &mut compiler.dir,
            &mut compiler.pool,
            &mut compiler.arena,
            &mut links,
            &mut json,
            &mut t,
            &mut tmp,
            &mut dst,
            &mut offsets,
        )
        .unwrap();
        if r as u32 != 0 {
            return Err(diag_to_wire_error(compiler.diagnostic(r, &t, &mut dst)));
        }
        let mut pos = 0;
        let frames = offsets[1..1 + 2 * offsets[0] as usize]
            .chunks_exact(2)
            .map(|pair| {
                let start = pos;
                pos = pair[0] as usize;
                StreamFrame {
                    bytes: dst[start..pos].to_vec(),
                    degraded_calcs: pair[1] as usize,
                }
            })
            .collect();
        Ok((frames, compiler.degraded_calcs()))
    }
}
impl JsonlCompiler {
    pub(crate) fn preview(&mut self, jsonl: &str) -> crate::diagnostics::DryRunReport {
        let mut plan = [0; 9];
        assert!(line_ffi::ss_preview_storage(jsonl.as_bytes(), &self.dir, &mut plan).unwrap());
        let [pool, words, links, json, tape, limit, _, rows, bytes] = plan.map(|n| n as usize);
        self.pool.resize(pool, 0);
        self.arena.resize(words, 0);
        let mut result = vec![0; 7 + 512 * 3];
        let mut errors = vec![0; rows];
        let mut data = vec![0; bytes];
        let count = line_ffi::ss_preview_scan(
            jsonl.as_bytes(),
            &mut self.dir,
            &mut self.pool,
            &mut self.arena,
            &mut vec![0; links],
            &mut vec![0; json],
            &mut vec![0; tape],
            &mut vec![0; words],
            &mut vec![0; limit],
            &mut errors,
            &mut data,
            &mut result,
        )
        .unwrap();
        assert_ne!(count, u32::MAX);
        let span = |w: u64| {
            let start = w as u32 as usize;
            &data[start..start + (w >> 32) as usize]
        };
        let diagnostics = errors[..5 * count as usize]
            .chunks_exact(5)
            .map(|row| {
                crate::diagnostics::describe(
                    row[0] as usize,
                    row[1] as u32,
                    std::str::from_utf8(span(row[2])).unwrap(),
                    std::str::from_utf8(span(row[3])).unwrap(),
                    span(row[4]),
                )
            })
            .collect();
        let preview_texts = result[6..6 + result[5] as usize]
            .iter()
            .map(|w| {
                let i = *w as u32 as usize;
                std::str::from_utf8(&self.pool[i..i + (*w >> 32) as usize])
                    .unwrap()
                    .to_owned()
            })
            .collect();
        crate::diagnostics::DryRunReport {
            ok: count == 0,
            skeleton_id: (result[1] != 0).then_some(result[0]),
            wire_bytes: result[1] as usize,
            degraded_calcs: result[2] as usize,
            node_count: result[3] as usize,
            cell_count: result[4] as usize,
            preview_texts,
            diagnostics,
        }
    }
}
