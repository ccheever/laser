mod limits;
use limits::{grow, low, position, width};
pub mod buffer;
/// Build-time generated product links for `apps/vim/terminal.contract`.
pub mod terminal_links {
    include!(concat!(env!("OUT_DIR"), "/terminal_links.rs"));
}

use buffer::Buffer;
use exact_plan::{Items, Value};
use exact_terminal::ibex::{
    BytecodeFormat, CallSignature, CompiledModule, EngineConfig, IbexModule, RuntimeFault, Shape,
};
use exact_terminal::CallHandler;
use std::path::{Path, PathBuf};

/// Precompiled `ibex3` bytecode for `apps/vim/app.ts` (built in `build.rs`).
pub const APP_IBC_BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/app.ibc"));

/// Embedded TypeScript modal reducer source (`apps/vim/app.ts`).
pub const APP_TS_SOURCE: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/app.ts"));

/// Construct the default precompiled `app.ts` module.
pub fn precompiled_app_module() -> CompiledModule {
    CompiledModule {
        name: "app.ts".into(),
        format: BytecodeFormat::Ibex,
        bytes: APP_IBC_BYTES.to_vec(),
    }
}

/// Path to `apps/vim/terminal.contract`.
pub fn terminal_contract_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("terminal.contract")
}

fn modal_state_shape() -> Shape {
    Shape::record(vec![
        ("mode".into(), Shape::String),
        ("row".into(), Shape::Number),
        ("col".into(), Shape::Number),
        ("count".into(), Shape::String),
        ("pending".into(), Shape::String),
        ("anchorRow".into(), Shape::Number),
        ("anchorCol".into(), Shape::Number),
        ("cmd".into(), Shape::String),
        ("lastSearch".into(), Shape::String),
        ("help".into(), Shape::Bool),
    ])
}

fn intent_shape() -> Shape {
    Shape::record(vec![
        ("kind".into(), Shape::String),
        ("text".into(), Shape::String),
        ("startRow".into(), Shape::Number),
        ("startCol".into(), Shape::Number),
        ("endRow".into(), Shape::Number),
        ("endCol".into(), Shape::Number),
        ("linewise".into(), Shape::Bool),
        ("toInsert".into(), Shape::Bool),
        ("after".into(), Shape::Bool),
        ("forward".into(), Shape::Bool),
    ])
}

fn step_signature() -> CallSignature {
    CallSignature {
        args: vec![
            modal_state_shape(),
            Shape::String,
            Shape::String,
            Shape::Number,
            Shape::Number,
        ],
        result: Some(Shape::record(vec![
            ("state".into(), modal_state_shape()),
            ("intents".into(), Shape::list(intent_shape())),
            ("message".into(), Shape::String),
        ])),
    }
}

/// Serializable modal state passed across the stateless `ibex3` seam.
#[derive(Clone, Debug)]
pub struct ModalState {
    pub mode: String,
    pub row: usize,
    pub col: usize,
    pub count: String,
    pub pending: String,
    pub anchor_row: usize,
    pub anchor_col: usize,
    pub cmd: String,
    pub last_search: String,
    pub help: bool,
}

impl Default for ModalState {
    fn default() -> Self {
        Self {
            mode: "normal".into(),
            row: 0,
            col: 0,
            count: String::new(),
            pending: String::new(),
            anchor_row: 0,
            anchor_col: 0,
            cmd: String::new(),
            last_search: String::new(),
            help: false,
        }
    }
}

impl ModalState {
    fn to_value(&self) -> Value {
        Value::Record(Items::from(vec![
            Value::str(&self.mode),
            Value::Number(self.row as f64),
            Value::Number(self.col as f64),
            Value::str(&self.count),
            Value::str(&self.pending),
            Value::Number(self.anchor_row as f64),
            Value::Number(self.anchor_col as f64),
            Value::str(&self.cmd),
            Value::str(&self.last_search),
            Value::Bool(self.help),
        ]))
    }

    fn from_value(v: &Value) -> Option<Self> {
        let Value::Record(f) = v else {
            return None;
        };
        if f.len() < 10 {
            return None;
        }
        Some(Self {
            mode: slot_str(f, 0).unwrap_or_else(|| "normal".into()),
            row: slot_usize(f, 1).unwrap_or(0),
            col: slot_usize(f, 2).unwrap_or(0),
            count: slot_str(f, 3).unwrap_or_default(),
            pending: slot_str(f, 4).unwrap_or_default(),
            anchor_row: slot_usize(f, 5).unwrap_or(0),
            anchor_col: slot_usize(f, 6).unwrap_or(0),
            cmd: slot_str(f, 7).unwrap_or_default(),
            last_search: slot_str(f, 8).unwrap_or_default(),
            help: slot_bool(f, 9).unwrap_or(false),
        })
    }
}

/// Host-side modal editor wiring stateless `ibex3` `RealmTemplate` + Rust `Buffer`.
pub struct VimHost {
    pub buffer: Buffer,
    pub modal: ModalState,
    pub message: String,
    pub top_row: usize,
    pub view_cols: usize,
    pub view_rows: usize,
    pub quit_requested: bool,
    pub last_seq: i64,
    pub js_faults: u64,
    signature: CallSignature,
    reducer: IbexModule,
}

fn message(code: u32, s: &str, i: usize, n: usize) -> String {
    let mut b = vec![0; s.len() + 96];
    let len = k::vim_message(code, s.as_bytes(), width(i), width(n), &mut b).unwrap();
    assert_ne!(len, u32::MAX);
    b.truncate(len as usize);
    String::from_utf8(b).unwrap()
}
impl VimHost {
    pub fn new(buffer: Buffer, cols: usize, rows: usize) -> Result<Self, String> {
        Self::with_module(
            buffer,
            cols,
            rows,
            precompiled_app_module(),
            EngineConfig::default(),
        )
    }

    /// Construct a `VimHost` with a precompiled `.ibc` module and custom `EngineConfig`
    /// (used for containment-fault testing without linking the TS compiler into the binary).
    pub fn with_module(
        buffer: Buffer,
        cols: usize,
        rows: usize,
        module: CompiledModule,
        config: EngineConfig,
    ) -> Result<Self, String> {
        let reducer = IbexModule::new(module, config)?;
        let message = match &buffer.path {
            Some(p) => message(16, &p.to_string_lossy(), buffer.lines.len(), 0),
            None => message(18, "", 0, 0),
        };
        Ok(Self {
            buffer,
            modal: ModalState::default(),
            message,
            top_row: 0,
            view_cols: cols.max(10),
            view_rows: rows.max(4),
            quit_requested: false,
            last_seq: 0,
            js_faults: 0,
            signature: step_signature(),
            reducer,
        })
    }

    pub fn open_file(path: &Path, cols: usize, rows: usize) -> Result<Self, String> {
        let buf = Buffer::open_file(path)?;
        Self::new(buf, cols, rows)
    }

    /// Swap the compiled `.ibc` module (for containment-fault tests without recreating the buffer).
    pub fn replace_module(&mut self, module: CompiledModule) {
        self.reducer.replace_module(module);
    }

    /// Number of Pair C `RealmTemplate` zero-`mmap` resets performed by `ibex3`.
    pub fn template_resets(&self) -> u64 {
        self.reducer.template_resets()
    }

    fn camera(&self) -> [u32; 10] {
        let m = &self.modal;
        [
            m.row,
            m.col,
            m.anchor_row,
            m.anchor_col,
            m.help as usize,
            self.top_row,
            self.view_cols,
            self.view_rows,
            self.buffer.lines.len(),
            self.buffer.dirty as usize,
        ]
        .map(width)
    }
    fn size(&mut self, c: usize, r: usize) {
        let s = k::vim_size(c as f64 * 8., r as f64 * 16.).unwrap();
        self.view_cols = (s >> 32) as usize;
        self.view_rows = low(s) as usize;
        self.visible()
    }
    fn visible(&mut self) {
        self.top_row = k::vim_top(
            position(self.top_row),
            position(self.modal.row),
            width(self.view_rows),
        )
        .unwrap() as usize
    }
    pub fn build_frame(&self) -> Value {
        let m = &self.modal;
        let b = &self.buffer;
        let name = b
            .path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "[No Name]".into());
        let mut bytes = vec![0; 4096];
        loop {
            let n = k::vim_frame(
                &self.camera(),
                &b.matches(),
                &b.document(),
                m.mode.as_bytes(),
                name.as_bytes(),
                m.count.as_bytes(),
                m.pending.as_bytes(),
                m.cmd.as_bytes(),
                self.message.as_bytes(),
                &mut bytes,
            )
            .unwrap();
            if n > 0 {
                return read(&mut &bytes[..n as usize]);
            }
            bytes.resize(grow(bytes.len()) as usize, 0)
        }
    }
    fn ex(&mut self, cmd: &str) {
        let mut arg = [0];
        let b = &mut self.buffer;
        let action = k::vim_ex(cmd.as_bytes(), width(b.lines.len()), b.dirty, &mut arg).unwrap();
        let p = arg[0] as usize;
        if action == 1 {
            self.modal.row = p;
            self.modal.col = 0;
            self.message = message(action, "", p, 0);
            return;
        }
        let tail = cmd[p..].trim();
        let target = (!tail.is_empty()).then(|| Path::new(tail));
        match action {
            2 | 5 => match b.save(target) {
                Ok(msg) => {
                    self.message = msg;
                    if action == 5 {
                        self.quit_requested = true
                    }
                }
                Err(e) => self.message = e,
            },
            3 | 6 | 7 => self.message = message(action, "", 0, 0),
            4 => self.quit_requested = true,
            8 => match Buffer::open_file(Path::new(tail)) {
                Ok(buf) => {
                    self.message = message(16, tail, buf.lines.len(), 0);
                    self.buffer = buf;
                    self.top_row = 0;
                    self.modal.row = 0;
                    self.modal.col = 0
                }
                Err(e) => self.message = e,
            },
            9 => {
                b.set_search("");
                self.message.clear()
            }
            10 => self.message = message(action, &cmd[..p], 0, 0),
            _ => {}
        }
    }
    fn intent(&mut self, intent: &Value, r: usize, c: usize) {
        let Value::Record(f) = intent else { return };
        let op = k::vim_intent(
            f.first().and_then(Value::as_str).unwrap_or("").as_bytes(),
            width(f.len()),
        )
        .unwrap();
        if op == 0 {
            return;
        }
        let text = f[1].as_str().unwrap_or("");
        let b = &mut self.buffer;
        let pos = match op {
            1..=7 => {
                let pos = b.call_edit(op, r, c, 0, 0, 0, text);
                let p = k::vim_position(op, position(r), position(c), width(pos.0), width(pos.1))
                    .unwrap();
                if !matches!(op, 2 | 3 | 6 | 7) {
                    return;
                }
                ((p >> 32) as usize, low(p) as usize)
            }
            8 | 9 => {
                let [sr, sc, er, ec] = [2, 3, 4, 5]
                    .map(|i| slot_usize(f, i).unwrap_or(if i % 2 == 0 { r } else { c }));
                let l = slot_bool(f, 6).unwrap_or(false);
                if op == 8 {
                    self.message = b.yank_range(sr, sc, er, ec, l);
                    return;
                }
                b.delete_range(sr, sc, er, ec, l, slot_bool(f, 7).unwrap_or(false))
            }
            10 => b.paste(r, c, slot_bool(f, 8).unwrap_or(true)),
            11 | 12 => {
                let p = b.call_edit(op, r, c, 0, 0, 0, "");
                self.message = message(op, "", b.m[12] as usize, 0);
                if b.m[12] != 1 {
                    return;
                }
                p
            }
            13 | 14 => {
                if op == 13 {
                    b.set_search(text)
                }
                let q = &b.search_query;
                if q.is_empty() {
                    self.message = message(op, q, 0, 0);
                    return;
                }
                let Some((x, y, i, n)) =
                    b.next_search_hit(r, c, op == 13 || slot_bool(f, 9).unwrap_or(true))
                else {
                    self.message = message(op, q, 0, 0);
                    return;
                };
                self.message = message(op, q, i, n);
                (x, y)
            }
            15 => {
                self.ex(text.trim());
                return;
            }
            _ => return,
        };
        (self.modal.row, self.modal.col) = pos
    }
    pub fn process_key(&mut self, chord: &str) {
        let (r, c) = (self.modal.row, self.modal.col);
        let args = [
            self.modal.to_value(),
            Value::str(chord),
            Value::str(self.buffer.line(r)),
            Value::Number(self.buffer.lines.len() as f64),
            Value::Number(k::vim_text_rows(width(self.view_rows)).unwrap() as f64),
        ];
        let step = k::vim_reducer(0, 0, true, false).unwrap();
        let reply = match step {
            1 => self.reducer.call("step", &args, Some(&self.signature)),
            _ => return,
        };
        let fields = match &reply {
            Ok(Value::Record(f)) => f.len(),
            _ => 0,
        };
        let action = k::vim_reducer(step, width(fields), reply.is_ok(), false).unwrap();
        match (action, reply) {
            (2, Ok(Value::Record(f))) => {
                if let Some(m) = ModalState::from_value(&f[0]) {
                    self.modal = m
                }
                if let Some(msg) = f[2].as_str().filter(|s| !s.is_empty()) {
                    self.message = msg.into()
                }
                if let Value::List(items) = &f[1] {
                    for item in items.iter() {
                        self.intent(item, r, c)
                    }
                }
            }
            (3, _) => {
                self.js_faults += 1;
                self.message = fault(3, "", "")
            }
            (4, Err(e)) => {
                self.js_faults = self.reducer.faults();
                self.message = fault(4, e.prefix(), &e.to_string())
            }
            _ => unreachable!(),
        }
        (self.modal.row, self.modal.col) =
            self.buffer
                .clamp_pos(self.modal.row, self.modal.col, self.modal.mode == "insert");
        self.visible()
    }
}
impl CallHandler for VimHost {
    fn call(&mut self, src: &str, args: &[Value]) -> Result<Value, String> {
        if !k::vim_dispatch(src.as_bytes()).unwrap() {
            return Err(fault(0, "", src));
        }
        if let (Some(Value::Number(w)), Some(Value::Number(h))) = (args.get(2), args.get(3)) {
            let s = k::vim_size(*w, *h).unwrap();
            self.size((s >> 32) as usize, low(s) as usize)
        }
        let seq = args.first().and_then(Value::as_number).unwrap_or(0.) as i64;
        let chord = args.get(1).and_then(Value::as_str).unwrap_or("");
        if k::vim_key(seq, self.last_seq, chord.as_bytes()).unwrap() {
            self.last_seq = seq;
            self.process_key(chord)
        }
        Ok(self.build_frame())
    }
    fn cursor_override(&self) -> Option<(usize, usize)> {
        let v = k::vim_cursor(
            &self.camera(),
            self.modal.mode.as_bytes(),
            self.modal.cmd.as_bytes(),
        )
        .unwrap();
        (v != u64::MAX).then_some(((v >> 32) as usize, low(v) as usize))
    }
    fn should_quit(&self) -> bool {
        self.quit_requested
    }
    fn on_resize(&mut self, c: usize, r: usize) {
        self.size(c, r)
    }
}
mod k {
    include!(env!("APP_BINDINGS"));
}
include!("wire.rs");
fn slot_str(fields: &Items, idx: usize) -> Option<String> {
    fields.get(idx).and_then(Value::as_str).map(str::to_owned)
}

fn slot_usize(fields: &Items, idx: usize) -> Option<usize> {
    match fields.get(idx) {
        Some(Value::Number(n)) if *n >= 0.0 => Some(*n as usize),
        _ => None,
    }
}

fn slot_bool(fields: &Items, idx: usize) -> Option<bool> {
    match fields.get(idx) {
        Some(Value::Bool(b)) => Some(*b),
        _ => None,
    }
}

fn fault(status: u32, prefix: &str, reason: &str) -> String {
    let mut b = vec![0; prefix.len() + reason.len() + 64];
    let n = k::vim_fault(status, prefix.as_bytes(), reason.as_bytes(), &mut b).unwrap();
    b.truncate(n as usize);
    String::from_utf8(b).unwrap()
}
