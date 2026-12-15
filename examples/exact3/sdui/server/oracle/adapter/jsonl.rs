use ss_bindings::ffi as line_ffi;
#[derive(Clone)]
pub struct JsonlCompiler {
    dir: Vec<u64>,
    pool: Vec<u8>,
    arena: Vec<u64>,
}
impl Default for JsonlCompiler {
    fn default() -> Self {
        Self {
            dir: vec![0; 1825],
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
        self.dir[11] as usize
    }
    pub fn line_no(&self) -> usize {
        self.dir[13] as usize
    }
    pub fn version(&self) -> u32 {
        (self.dir[9] as u32).max(1)
    }
    pub fn feed_line(&mut self, line: &str) -> Result<Vec<StreamFrame>, WireError> {
        self.feed_line_checked(line).map_err(diag_to_wire_error)
    }
    pub fn feed_line_checked(&mut self, line: &str) -> Result<Vec<StreamFrame>, JsonlDiagnostic> {
        let n = line.len();
        self.arena.resize(self.dir[8] as usize + 8 * n + 64, 0);
        self.pool.resize(self.dir[7] as usize + n + 82192 + 512, 0);
        let mut links = vec![0; n];
        let mut json = vec![0; 8 * n + 64];
        let mut t = vec![0; 3 * n + 3];
        let mut tmp = vec![0; self.arena.len()];
        let mut dst = vec![0; 1 << 20];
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
        let code = match r as u32 {
            1 | 2 => "JSON_SYNTAX",
            3 => "MISSING_FIELD",
            4 => "UNKNOWN_OP",
            5 => "NON_TEXT_SINK",
            6 => "UNKNOWN_FIELD",
            7 => "BUDGET_EXCEEDED",
            10 => "UNKNOWN_KIND",
            11 => "UNKNOWN_REF",
            12 => "KIND_MISMATCH",
            13 => "CYCLIC_PARENT",
            14 => "UNKNOWN_STYLE",
            15 => "UNKNOWN_FMT",
            16 => "MISSING_INIT",
            17 => "UNSUPPORTED_NODE_KIND",
            40 => "CYCLE_DETECTED",
            _ => "GRAPH_INVALID",
        };
        let mut spans = [0; 2];
        let n = line_ffi::ss_diagnostic(r, _t, &self.dir, &self.arena, &self.pool, _dst, &mut spans)
            .unwrap() as usize;
        let text = |x: u64| {
            let i = x as u32 as usize;
            std::str::from_utf8(&self.pool[i..i + (x >> 32) as usize]).unwrap()
        };
        let field = match r as u32 {
            10 | 17 => "kind",
            13 => "parent",
            14 => "style",
            15 => "fmt",
            40 => "calcs",
            _ => text(spans[1]),
        };
        JsonlDiagnostic::new(
            self.line_no(),
            text(spans[0]),
            field,
            code,
            code,
            (n > 0).then(|| String::from_utf8(_dst[..n].to_vec()).unwrap()),
        )
    }
    pub fn compile_document(jsonl: &str) -> Result<(Vec<StreamFrame>, usize), WireError> {
        let mut compiler = Self::new();
        let n = jsonl.len();
        let len = jsonl.split('\n').map(str::len).max().unwrap_or(0);
        let count = jsonl.as_bytes().iter().filter(|v| **v == 10).count() + 1;
        compiler.pool.resize(n + count * 8 + 82464, 0);
        compiler.arena.resize(n * 8 + count * 64, 0);
        let mut links = vec![0; len];
        let mut json = vec![0; 8 * len + 64];
        let mut t = vec![0; 3 * len + 3];
        let mut tmp = vec![0; compiler.arena.len()];
        let mut dst = vec![0; 1 << 20];
        let mut offsets = vec![0; 4 * count + 1];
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
    pub(crate) fn preview(
        &mut self,
        mut diagnostics: Vec<JsonlDiagnostic>,
    ) -> crate::diagnostics::DryRunReport {
        let mut result = vec![0; 6 + 512 * 3];
        let mut tmp = vec![0; self.arena.len()];
        self.pool.resize(self.dir[7] as usize + (1 << 20), 0);
        let status = line_ffi::ss_dry_run_widget(
            &self.dir,
            &self.arena,
            diagnostics.len() as u32,
            &mut self.pool,
            &mut tmp,
            &mut result,
        )
        .unwrap();
        let (field, code) = match status {
            0 | 1 => ("", ""),
            2 => ("op", "MISSING_DONE"),
            3 => ("when", "EVAL_ERROR"),
            4 => ("text", "EVAL_ERROR"),
            5 => ("", "GRAPH_INVALID"),
            _ => ("", "BUDGET_EXCEEDED"),
        };
        if status > 1 {
            diagnostics.push(JsonlDiagnostic::new(
                self.line_no(),
                "done",
                field,
                code,
                code,
                None,
            ))
        }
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
            ok: status == 0,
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
