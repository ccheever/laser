mod k {
    include!(concat!(env!("S"), "/out/ce.rs"));
}
fn narrow(n: usize) -> u32 {
    assert_eq!(
        k::ce_access(n as u64, 1u64 << 32).unwrap(),
        0,
        "portable word overflow"
    );
    u32::try_from(n).unwrap()
}
fn table_index(id: u64, len: usize) -> usize {
    assert_eq!(
        k::ce_access(id, len as u64).unwrap(),
        0,
        "plan index out of bounds"
    );
    id as usize
}
fn dec(s: &mut &[u8]) -> Value {
    unpack(s, None)
}
// When decoding an in-place update, map unchanged wire spans to the
// original Rust handles. K performs both normalization and bit comparison.
fn unpack(s: &mut &[u8], original: Option<&Value>) -> Value {
    mapped(s, original, None)
}
fn decode(s: &mut &[u8], original: Option<&Value>, ctx: Option<&Origins<'_>>) -> Value {
    if let Some(old) = original {
        let bytes = val(old);
        if k::ce_equal(&bytes, &s[..bytes.len()], true).unwrap() == 1 {
            *s = &s[bytes.len()..];
            return old.clone();
        }
    }
    fn take<'a>(s: &mut &'a [u8], n: usize) -> &'a [u8] {
        let (a, b) = s.split_at(n);
        *s = b;
        a
    }
    let t = take(s, 1)[0];
    match t {
        0 => Value::Number(f64::from_le_bytes(take(s, 8).try_into().unwrap())),
        1 => Value::Bool(take(s, 1)[0] != 0),
        3 => Value::NONE,
        4 => Value::Unit,
        5 => Value::some(mapped(
            s,
            match original {
                Some(Value::Option(Some(v))) => Some(v.as_ref()),
                _ => None,
            },
            ctx,
        )),
        _ => {
            let n = u32::from_le_bytes(take(s, 4).try_into().unwrap()) as usize;
            if t == 2 {
                return Value::str(std::str::from_utf8(take(s, n)).unwrap());
            }
            let xs = (0..n)
                .map(|i| {
                    mapped(
                        s,
                        match original {
                            Some(Value::Record(xs) | Value::List(xs)) => xs.get(i),
                            _ => None,
                        },
                        ctx,
                    )
                })
                .collect();
            match t {
                13 => Value::record(xs),
                14 => Value::list(xs),
                _ => panic!("invalid K result"),
            }
        }
    }
}
const BAD: u32 = u32::MAX;
// R12: the reference's `n + 1`, `argument + 1`, `pc as u32 + 1`,
// `step.pc + 1` and `MAX - used` panic exactly when this build checks
// integer overflow (`-C overflow-checks`), which is set independently of
// `debug_assertions`. Measure the setting once, on a value the optimizer
// cannot see.
#[cfg(not(panic = "unwind"))]
compile_error!("the overflow probe needs panic=unwind");
fn overflow_checks() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let x = std::hint::black_box(u8::MAX);
        let panicked = std::panic::catch_unwind(|| std::hint::black_box(x + 1)).is_err();
        std::panic::set_hook(hook);
        panicked
    })
}
// A K slice length is a u32: buffers grow by doubling up to that bound.
fn grown(len: usize) -> usize {
    assert!(len < u32::MAX as usize, "K buffer at the u32 slice bound");
    len.saturating_mul(2).min(u32::MAX as usize)
}
fn output(mut call: impl FnMut(&mut [u8]) -> u32) -> Result<String, u32> {
    let mut buf = vec![0; 256];
    loop {
        let n = call(&mut buf);
        if n == BAD - 2 {
            buf.resize(grown(buf.len()), 0);
            continue;
        }
        if n as usize > buf.len() {
            return Err(n);
        }
        buf.truncate(n as usize);
        return Ok(String::from_utf8(buf).unwrap());
    }
}
pub fn untyped(v: &Value, out: &mut String) {
    let bytes = val(v);
    let mut stack = vec![0; 64];
    *out = output(|dst| loop {
        let n = k::ce_untyped(&bytes, out.as_bytes(), &mut stack, dst).unwrap();
        if n != BAD - 7 {
            break n;
        }
        stack.resize(grown(stack.len()), 0);
    })
    .unwrap()
}
pub mod native_props {
    use super::*;
    pub fn serialize(xs: &[Value]) -> Option<String> {
        let bytes = seq(xs);
        output(|dst| {
            let n = dst.len();
            k::ce_serialize(&bytes, dst, &mut vec![0; n], &mut vec![0; n]).unwrap()
        })
        .ok()
    }
}
pub mod format {
    fn builtin(id: u32, args: &[Value]) -> Option<Value> {
        let bytes = seq(args);
        output(|dst| k::ce_format(id, &bytes, &[], dst).unwrap())
            .ok()
            .map(Value::from)
    }
    pub fn fixed(args: &[Value]) -> Option<Value> {
        builtin(49, args)
    }
    pub fn decimal(args: &[Value]) -> Option<Value> {
        builtin(50, args)
    }
    pub fn format_date(args: &[Value]) -> Option<Value> {
        builtin(29, args)
    }
    pub fn format_day(args: &[Value]) -> Option<Value> {
        builtin(51, args)
    }
    pub fn format_number(args: &[Value]) -> Option<Value> {
        builtin(30, args)
    }
    use super::*;
    pub fn formatting(f: exact_plan::Stdlib, args: &[Value], p: &Plan) -> Option<Value> {
        let mut tables = vec![];
        for row in &p.locales {
            for id in [row.name, row.format] {
                let bytes = p.str(id).as_bytes();
                word(&mut tables, bytes.len());
                tables.extend(bytes)
            }
        }
        let args = seq(args);
        output(|dst| k::ce_format_plan(f as u32, &args, &tables, dst).unwrap())
            .ok()
            .map(Value::from)
    }
}
pub use format::formatting;
pub fn equivalent(a: &Value, b: &Value) -> bool {
    k::ce_equal(&val(a), &val(b), true).unwrap() == 1
}
pub fn equal(a: &Value, b: &Value) -> Option<bool> {
    match k::ce_equal(&val(a), &val(b), false).unwrap() {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}
pub fn format_number(n: f64) -> String {
    output(|dst| k::ce_numeric(n.to_bits(), 0, 0, dst).unwrap()).unwrap()
}
impl Demand {
    pub fn merge(self, b: Self) -> Self {
        use Demand::*;
        [Observe, More, Retry, MoreOrRetry, Refresh]
            [k::ce_merge(self as u32, b as u32).unwrap() as usize]
    }
}
fn question_tag(site: QuestionSite) -> (u64, u64) {
    match site {
        QuestionSite::Gate => (1, 0),
        QuestionSite::Argument(i) => (2, i as u64),
        QuestionSite::List => (3, 0),
        QuestionSite::Key => (4, 0),
        QuestionSite::PageKey => (5, 0),
        QuestionSite::Continuation => (6, 0),
    }
}
impl Trap {
    pub fn asking(self, site: QuestionSite) -> Self {
        let (tag, arg) = question_tag(site);
        assert!(k::ce_asking(&mut [0; 8], tag, arg).unwrap());
        Self::Question {
            site,
            cause: Box::new(self),
        }
    }
}
fn trap(tag: u32, pc: usize, op: u8, arg: u32) -> Trap {
    use Trap::*;
    match tag {
        1 => Malformed { pc },
        2 => StackUnderflow { pc },
        3 => UnwrapNone { pc },
        4 => TypeMismatch {
            pc,
            op: Opcode::from_wire(op).unwrap(),
        },
        5 => WriteNotDeclared { pc, slot: arg },
        6 => BadParam {
            pc,
            index: arg as u16,
        },
        7 => BadScope {
            pc,
            depth: arg as u16,
        },
        8 => BadField {
            pc,
            index: arg as u16,
        },
        9 => BadJump { pc, target: arg },
        10 => StringTooLong { pc },
        11 => CallDepth { pc },
        12 => ValueTooLarge { pc },
        13 => ValueTooDeep { pc },
        14 => IterationLimit { pc },
        15 => RangeCount {
            pc,
            non_finite: arg != 0,
        },
        16 => PathParameter { pc },
        17 => Arity {
            pc,
            expected: arg as usize,
        },
        18 => CallLimit { pc },
        19 => NonFiniteKey { pc },
        20 => NoResult,
        _ => panic!("unexpected K status {tag} at {pc}"),
    }
}
#[derive(Clone, Copy)]
pub struct ValueSize([u64; 5]);
impl ValueSize {
    pub fn add(&mut self, child: Self, pc: usize) -> Result<(), Trap> {
        match k::ce_budget_add(&mut self.0, &child.0).unwrap() {
            0 => Ok(()),
            e => Err(trap(e, pc, 0, 0)),
        }
    }
    pub fn container() -> Self {
        let mut state = [0; 5];
        assert_eq!(k::ce_budget(&mut state, 0, &[]).unwrap(), 0);
        Self(state)
    }
    pub fn add_value(&mut self, child: &Value, pc: usize) -> Result<(), Trap> {
        match k::ce_budget(&mut self.0, 1, &val(child)).unwrap() {
            0 => Ok(()),
            e => Err(trap(e, pc, 0, 0)),
        }
    }
    pub fn remaining(&self) -> (u64, usize) {
        if overflow_checks() {
            assert_eq!(
                k::ce_budget_left(&self.0).unwrap(),
                0,
                "attempt to subtract with overflow"
            );
        }
        (self.0[3], self.0[4] as usize)
    }
}
pub fn supported_opcode(op: Opcode) -> bool {
    k::ce_instruction_width(op as u32).unwrap() != BAD
}
pub fn instruction(r: &mut Reader<'_>) -> Result<(Opcode, [u64; 3]), Trap> {
    let err = Trap::Malformed { pc: r.position() };
    let op = r.u8().map_err(|_| err.clone())?;
    let width = k::ce_instruction_width(op as u32).unwrap();
    if width == BAD {
        return Err(err);
    }
    let mut bytes = vec![op];
    let mut offset = 0;
    while offset < width {
        let n = k::ce_operand_width(op.into(), offset).unwrap();
        if n == 0 {
            return Err(err);
        }
        bytes.extend_from_slice(r.bytes(n as usize).map_err(|_| err.clone())?);
        offset += n;
    }
    let mut args = [0; 4];
    if k::ce_instruction(&bytes, 0, &mut args).unwrap() == BAD {
        return Err(err);
    }
    Ok((
        Opcode::from_wire(args[0] as u8).unwrap(),
        args[1..].try_into().unwrap(),
    ))
}
pub struct Frame<'a> {
    dispatch: &'a mut dyn FnMut(&mut dyn Scope, u32, &Step) -> Result<(), Trap>,
    pub plan: &'a Plan,
    pub scope: &'a mut dyn Scope,
}
type Handler = fn(&mut Frame<'_>, &Step) -> Result<(), Trap>;
#[derive(Clone)]
pub struct Step {
    pub run: Handler,
    pub pc: usize,
    pub operand: u64,
}
fn projected(f: &mut Frame<'_>, s: &Step) -> Result<(), Trap> {
    (f.dispatch)(f.scope, 62, s)
}
fn symbol(head: u32) -> Option<Handler> {
    SYMBOLS
        .iter()
        .find(|(tag, _)| *tag == head)
        .map(|(_, f)| *f)
}
pub fn supports(name: &str) -> bool {
    k::ce_opcode(name.as_bytes()).unwrap() != BAD
}
pub fn handler(op: Opcode) -> Option<Handler> {
    symbol(k::ce_handler(op as u32, false).unwrap())
}
pub fn linked_body(bytes: &[u8]) -> Result<String, String> {
    let mut steps = vec![0; bytes.len() * 2];
    let mut buf = vec![0; bytes.len() * 160 + 128];
    let n = k::ce_linked_body(bytes, &mut steps, &mut buf).unwrap();
    assert!(n >> 32 <= 1);
    buf.truncate(n as u32 as usize);
    let text = String::from_utf8(buf).unwrap();
    if n >> 32 == 0 {
        Ok(text)
    } else {
        Err(text)
    }
}
pub fn lower(bytes: &[u8]) -> Result<Vec<Step>, String> {
    let mut steps = vec![0; bytes.len() * 2];
    let n = k::ce_lower(bytes, &mut steps).unwrap();
    if n >> 32 != 0 {
        return Err(linked_body(bytes).unwrap_err());
    }
    Ok(steps[..n as usize * 2]
        .chunks_exact(2)
        .map(|p| Step {
            run: symbol(p[0] as u32).unwrap(),
            pc: (p[0] >> 32) as usize,
            operand: p[1],
        })
        .collect())
}
pub fn run(steps: &[Step], p: &Plan, scope: &mut dyn Scope) -> Result<Value, Trap> {
    drive(steps, p, scope, 0, &[])
}
pub fn run_at_depth(
    steps: &[Step],
    p: &Plan,
    scope: &mut dyn Scope,
    depth: usize,
) -> Result<Value, Trap> {
    drive(steps, p, scope, depth, &[])
}
pub fn run_with_locals(
    steps: &[Step],
    p: &Plan,
    scope: &mut dyn Scope,
    locals: &[Value],
) -> Result<Value, Trap> {
    drive(steps, p, scope, 0, locals)
}
fn drive(
    steps: &[Step],
    p: &Plan,
    scope: &mut dyn Scope,
    depth: usize,
    locals: &[Value],
) -> Result<Value, Trap> {
    let mut state = [0; 23];
    state[2] = depth as u64;
    execute(
        steps,
        p,
        scope,
        locals,
        &mut state,
        &[],
        &[],
        &mut |_, _, _, _| unreachable!(),
    )
}
impl Step {
    pub fn projected_length(&mut self, slot: SlotsId, index: u32) {
        let mut words = [0, self.operand];
        assert!(k::ce_projected_length(slot.0, index, &mut words).unwrap());
        self.operand = words[1];
        self.run = symbol(words[0] as u32).unwrap();
    }
}
type Marker<'a> =
    dyn FnMut(usize, &mut dyn Scope, &[Value], bool) -> Result<Option<Value>, Trap> + 'a;
pub fn run_marked<F>(
    steps: &[Step],
    code: &[u8],
    p: &Plan,
    scope: &mut dyn Scope,
    markers: &[u32],
    mut at: F,
) -> Result<Value, Trap>
where
    F: FnMut(usize, &mut dyn Scope, &[Value], bool) -> Result<Option<Value>, Trap>,
{
    execute(steps, p, scope, &[], &mut [0; 23], code, markers, &mut at)
}
fn execute(
    steps: &[Step],
    p: &Plan,
    scope: &mut dyn Scope,
    locals: &[Value],
    state: &mut [u64; 23],
    wire: &[u8],
    markers: &[u32],
    at: &mut Marker<'_>,
) -> Result<Value, Trap> {
    let mut plan = vec![];
    for l in [
        p.strings.len(),
        p.slots.len(),
        p.derives.len(),
        p.types.len(),
        p.resources.len(),
        p.mutations.len(),
    ] {
        word(&mut plan, l)
    }
    for ty in &p.types {
        word(&mut plan, ty.fields.len as usize)
    }
    // The scope's routes are asked for at each routing call (request 169),
    // as Rust's call asks, not once per run.
    plan.push(0);
    let mut code = vec![];
    let mut positions = vec![];
    for s in steps {
        let tag = SYMBOLS
            .iter()
            .find(|(_, f)| std::ptr::fn_addr_eq(s.run, *f))
            .map_or(61, |(head, _)| *head);
        let head = k::ce_handler_word(tag, s.operand).unwrap();
        positions.push(s.pc as u64);
        code.extend([(s.pc as u64) << 32 | head as u64, s.operand])
    }
    if k::ce_mark_host(&mut code, &positions, wire, markers).unwrap() != 0 {
        return Err(Trap::Malformed { pc: 0 });
    }
    code.extend(positions);
    state[1] = steps.len() as u64;
    state[22] = u64::from(overflow_checks());

    let mut io = Storage {
        mem: vec![0; 1024],
        saved: vec![0; 1024],
        h: vec![0; 8192],
        tmp: vec![0; 4096],
        aux: vec![0; 2048],
        text: vec![0; 4096],
        schema: vec![0; 4096],
        handles: Default::default(),
    };
    io.handles.lend(6, &Value::list(locals.to_vec()));
    dispatch(
        steps,
        p,
        scope,
        state,
        at,
        markers,
        &code,
        &plan,
        &mut io,
        seq(locals),
    )?
    .ok_or(Trap::NoResult)
}
struct Storage {
    mem: Vec<u32>,
    saved: Vec<u32>,
    h: Vec<u8>,
    tmp: Vec<u8>,
    aux: Vec<u32>,
    text: Vec<u8>,
    schema: Vec<u8>,
    handles: Handles,
}
impl Storage {
    fn advance(&mut self, code: &[u64], plan: &[u8], reply: &[u8], state: &mut [u64; 23]) -> u32 {
        // Retry only the pure interval after the last effect. K copies and
        // relocates the active words. The response stays borrowed throughout.
        let mut before = *state;
        assert!(k::ce_rebase(&mut before, &self.mem, &mut self.saved).unwrap());
        loop {
            let tag = k::ce_drive(
                code,
                plan,
                reply,
                state,
                &mut self.mem,
                &mut self.h,
                &mut self.tmp,
                &mut self.aux,
                &mut self.text,
                &mut self.schema,
            )
            .unwrap();
            if tag == BAD - 7 {
                self.mem.resize(grown(self.mem.len()), 0);
            } else if tag == BAD - 2 {
                self.h.resize(grown(self.h.len()), 0);
                self.tmp.resize(grown(self.tmp.len()), 0);
                self.aux.resize(grown(self.aux.len()), 0);
                self.text.resize(grown(self.text.len()), 0);
                self.schema.resize(grown(self.schema.len()), 0);
            } else {
                self.saved.resize(self.mem.len(), 0);
                return tag;
            }
            *state = before;
            assert!(k::ce_rebase(state, &self.saved, &mut self.mem).unwrap());
        }
    }
}
fn dispatch(
    steps: &[Step],
    p: &Plan,
    scope: &mut dyn Scope,
    state: &mut [u64; 23],
    at: &mut Marker<'_>,
    markers: &[u32],
    code: &[u64],
    plan: &[u8],
    io: &mut Storage,
    mut reply: Vec<u8>,
) -> Result<Option<Value>, Trap> {
    loop {
        let tag = io.advance(code, plan, &reply, state);
        let Storage {
            mem,
            h,
            tmp,
            handles,
            ..
        } = io;
        let pc = state[10] as usize;
        let op = state[11] as u8;
        let arg = state[12] as u32;
        let read = |i: usize| handles.read(mem[i], h, mem, state);
        let off = state[3] as usize;
        let args = |n: usize| (off..off + n).map(read).collect::<Vec<_>>();
        let operand = || {
            if state[17] != 0 {
                state[19]
            } else {
                steps[state[7] as usize - 1].operand
            }
        };
        let cut = |scope: &dyn Scope, owner: Option<exact_plan::ArmsId>| {
            scope
                .cut(owner.map(|id| p.arm(id).region.0))
                .map(u32::from)
                .unwrap_or(BAD)
        };
        let response = match tag {
            0 => return Ok(Some(handles.read(arg, h, mem, state))),
            102 => Value::str(p.str(exact_plan::StrId(arg))),
            106 | 162 => {
                if tag == 106 && state[2] != 0 {
                    if let Some(id) = p.slot(SlotsId(arg)).owner {
                        let e = k::ce_scope_cut(state, cut(scope, Some(id))).unwrap();
                        if e != 0 {
                            return Err(trap(e, pc, op, 0));
                        }
                    }
                }
                scope.slot(SlotsId(arg), pc)?
            }
            107 => match p.unsettled_body(arg) {
                None => scope.derive(arg, pc)?,
                Some(row) => match scope.component_prop(p, arg, pc, state[2] as usize)? {
                    Some(v) => v,
                    None => {
                        let mut child = [0; 23];
                        let e = k::ce_enter(state, cut(scope, row.owner), &mut child).unwrap();
                        if e != 0 {
                            return Err(trap(e, pc, op, 0));
                        }
                        let body = scope.executable(arg).ok_or(Trap::Malformed { pc })?;
                        let value = execute(&body, p, scope, &[], &mut child, &[], &[], at)?;
                        assert!(k::ce_leave(state, &child).unwrap());
                        value
                    }
                },
            },
            108 | 143 | 145 | 153 | 156..=160 => {
                use ResourcePart::*;
                let part = match tag {
                    108 => Value,
                    143 => Pending,
                    145 => Failed,
                    153 => Current,
                    156 => HasMore,
                    157 => Capped,
                    158 => PendingMore,
                    159 => FailedMore,
                    _ => FailureMore,
                };
                scope.resource(arg, part, pc)?
            }
            133 if arg == 0 => Value::Number(scope.clock().ok_or(Trap::TypeMismatch {
                pc,
                op: Opcode::Call,
            })?),
            133 => scope.geometry(
                if arg == 31 {
                    exact_plan::Stdlib::Frame
                } else {
                    exact_plan::Stdlib::Measure
                },
                &args(k::ce_roster(arg).unwrap() as usize),
                pc,
            )?,
            134 => {
                scope.store(SlotsId(arg), read(off), pc)?;
                reply.clear();
                continue;
            }
            135 | 141 => {
                let v = operand();
                let values = args(v as u16 as usize);
                if tag == 135 {
                    scope.command(exact_plan::StrId((v >> 16) as u32), values, pc)?
                } else {
                    scope.send(
                        (v >> 40) as usize,
                        exact_plan::StrId(((v >> 16) & 0xffffff) as u32),
                        values,
                        pc,
                    )?
                }
                reply.clear();
                continue;
            }
            142 | 154 | 155 => {
                scope.demand(
                    arg as usize,
                    match tag {
                        142 => Demand::Refresh,
                        154 => Demand::More,
                        _ => Demand::Retry,
                    },
                    pc,
                )?;
                reply.clear();
                continue;
            }
            144 | 151 => scope.mutation(arg as usize, tag == 151, pc)?,
            150 => scope.resource_failure(arg as usize, pc)?,
            152 => scope.mutation_failure(arg as usize, pc)?,
            163 | 164 => {
                if overflow_checks() {
                    assert!(
                        !k::ce_marker_overflow(state[10]).unwrap(),
                        "attempt to add with overflow"
                    );
                }
                let values = (mem.len() / 4..state[5] as usize)
                    .map(read)
                    .collect::<Vec<_>>();
                let index = if arg == 32766 {
                    k::ce_marker_index(markers, pc as u32).unwrap()
                } else {
                    arg
                };
                let made = at(index as usize, scope, &values, tag == 163)?;
                if tag == 163 {
                    if let Some(v) = &made {
                        handles.lend(state[8] as u32, v);
                    }
                }
                reply = if tag == 163 {
                    made.as_ref().map(val).unwrap_or_default()
                } else {
                    vec![]
                };
                continue;
            }
            109 => scope.param(arg as u16, pc)?,
            110 => scope.item(arg as u16, pc)?,
            111 => scope.bound(arg as u16, pc)?,
            147 => scope.index(arg as u16, pc)?,
            165 | 166 => {
                if tag == 165 {
                    let msg = dec(&mut &tmp[..arg as usize]);
                    let head = if state[17] != 0 {
                        state[18]
                    } else {
                        code[(state[7] as usize - 1) * 2]
                    };
                    let id = (head >> 8) & 255;
                    let intent = ["open", "push", "replace", "back", "select", "go", "reset"]
                        [(id - 8) as usize];
                    scope.refuse(intent, msg.as_str().unwrap())
                } else {
                    scope.note_route_reset()
                }
                reply.clear();
                continue;
            }
            169 => {
                reply = match scope.routes() {
                    Some(r) => table_bytes(r),
                    None => val(&Value::Unit),
                };
                continue;
            }
            167 => {
                let raw = read(off - 1);
                resolve(scope.routes().unwrap(), raw.as_str().unwrap())
            }
            168 => return Ok(None),
            161 => {
                let s = &steps[state[7] as usize - 1];
                let mut result = None;
                let mut invoke = |scope: &mut dyn Scope, token: u32, step: &Step| {
                    if !k::ce_delegate(state, token, step.pc as u64, step.operand).unwrap() {
                        return Err(Trap::Malformed { pc: step.pc });
                    }
                    result = dispatch(steps, p, scope, state, at, markers, code, plan, io, vec![])?;
                    Ok(())
                };
                (s.run)(
                    &mut Frame {
                        dispatch: &mut invoke,
                        plan: p,
                        scope,
                    },
                    s,
                )?;
                if result.is_some() {
                    return Ok(result);
                }
                reply.clear();
                continue;
            }
            26 => panic!("attempt to add with overflow"),
            e => return Err(trap(e, pc, op, arg)),
        };
        reply = val(&response);
        if tag != 162 {
            handles.lend(state[8] as u32, &response);
        }
    }
}
pub const ONE_NAN: u64 = 0x7ff8000000000000;
pub fn held_bits(n: f64) -> u64 {
    k::ce_held_bits(n.to_bits()).unwrap()
}
pub fn same(a: &Value, b: &Value) -> bool {
    let shared = match (a, b) {
        (Value::List(x), Value::List(y)) | (Value::Record(x), Value::Record(y)) => {
            exact_plan::Items::ptr_eq(x, y)
        }
        (Value::Option(Some(x)), Value::Option(Some(y))) => std::rc::Rc::ptr_eq(x, y),
        (exact_plan::str_value!(), _) => Value::same_str(a, b),
        _ => false,
    };
    k::ce_same(&val(a), &val(b), shared).unwrap()
}
pub fn one_nan(v: Value) -> Value {
    let mut data = val(&v);
    assert!(k::ce_one_nan(&mut data).unwrap());
    unpack(&mut &data[..], Some(&v))
}
#[derive(Clone, Copy)]
pub enum ValueError {
    Type,
    NonFinite,
    StringTooLong,
}
pub fn check_value(
    p: &Plan,
    ty: exact_plan::TypesId,
    v: &Value,
    capture: bool,
) -> Result<(), ValueError> {
    use exact_plan::TypeKind::*;
    let mut rows = vec![];
    let mut fields = vec![];
    let mut names = vec![];
    for (i, row) in p.types.iter().enumerate() {
        let tag = match row.kind {
            Number => 0,
            Bool => 1,
            String => 2,
            Unit => 4,
            Option => 5,
            Record => 13,
            List => 14,
        };
        rows.extend([
            tag,
            row.elem.map_or(BAD, |id| id.0),
            narrow(fields.len() / 2),
            row.fields.len,
            p.list_maxima.get(i).map_or(0, |m| m.maximum),
        ]);
        for id in row.fields.iter() {
            let field = p.field(id);
            fields.extend([field.ty.0, narrow(names.len())]);
            let s = p.str(field.name);
            word(&mut names, s.len());
            names.extend(s.as_bytes());
        }
    }
    let bytes = val(v);
    let mut stack = vec![0; 192];
    let status = loop {
        let n =
            k::ce_check_value(&bytes, ty.0, capture, &rows, &fields, &names, &mut stack).unwrap();
        if n != BAD - 7 {
            break n;
        }
        stack.resize(grown(stack.len()), 0);
    };
    match status {
        0 => Ok(()),
        2 => Err(ValueError::NonFinite),
        3 => Err(ValueError::StringTooLong),
        _ => Err(ValueError::Type),
    }
}

// Flatten public error discriminants to the K message interface.
impl Trap {
    fn project(&self) -> (Vec<u64>, &'static str) {
        use Trap::*;
        let mut e = vec![0; 4];
        let mut node = self;
        loop {
            let mut row = [0; 8];
            let (t, id) = match node {
                Reader { site, cause } => {
                    let (tag, id) = match site {
                        ReadSite::Derive(d) => (1, d.0 as u64),
                        ReadSite::Binding(b) => (2, b.0 as u64),
                        ReadSite::Resource(i) => (3, *i as u64),
                        ReadSite::Region(i) => (4, *i as u64),
                    };
                    assert!(k::ce_at(&mut row, tag, id).unwrap());
                    node = cause;
                    (row[4], row[5])
                }
                Question { site, cause } => {
                    let (tag, id) = question_tag(*site);
                    assert!(k::ce_asking(&mut row, tag, id).unwrap());
                    node = cause;
                    (row[6] + 4, row[7])
                }
                _ => break,
            };
            e.extend([t, id, 0, 0]);
        }
        let (code, pc, op, detail, text) = match node {
            Reader { .. } | Question { .. } => unreachable!(),
            Malformed { pc } => (1, *pc, 0, 0, ""),
            StackUnderflow { pc } => (2, *pc, 0, 0, ""),
            UnwrapNone { pc } => (3, *pc, 0, 0, ""),
            TypeMismatch { pc, op } => (4, *pc, *op as u64, 0, ""),
            WriteNotDeclared { pc, slot } => (5, *pc, 0, *slot as u64, ""),
            BadParam { pc, index } => (6, *pc, 0, *index as u64, ""),
            BadScope { pc, depth } => (7, *pc, 0, *depth as u64, ""),
            BadField { pc, index } => (8, *pc, 0, *index as u64, ""),
            BadJump { pc, target } => (9, *pc, 0, *target as u64, ""),
            StringTooLong { pc } => (10, *pc, 0, 0, ""),
            CallDepth { pc } => (11, *pc, 0, 0, ""),
            ValueTooLarge { pc } => (12, *pc, 0, 0, ""),
            ValueTooDeep { pc } => (13, *pc, 0, 0, ""),
            IterationLimit { pc } => (14, *pc, 0, 0, ""),
            RangeCount { pc, non_finite } => (15, *pc, 0, *non_finite as u64, ""),
            PathParameter { pc } => (16, *pc, 0, 0, ""),
            Arity { pc, expected } => (17, *pc, 0, *expected as u64, ""),
            CallLimit { pc } => (18, *pc, 0, 0, ""),
            NonFiniteKey { pc } => (19, *pc, 0, 0, ""),
            NoResult => (20, 0, 0, 0, ""),
            // The tag records presence. The entire position is payload.
            NonFiniteSourceArgument {
                pc: Some(pc),
                argument,
            } => (21, *pc, 0, *argument as u64, ""),
            NonFiniteSourceArgument { pc: None, argument } => (25, 0, 0, *argument as u64, ""),
            Constraint(s) => (22, 0, 0, 0, *s),
            SlotValue { slot, typed } => (23, *slot, 0, *typed as u64, ""),
            MissingCapability { pc, capability } => (24, *pc, 0, 0, *capability),
        };
        e[..4].copy_from_slice(&[code, pc as u64, op, detail]);
        (e, text)
    }
    pub fn at(self, site: ReadSite) -> Self {
        let mut row = [0; 8];
        if matches!(self, Self::Reader { .. }) {
            row[4] = 1
        }
        if matches!(self, Self::SlotValue { .. }) {
            row[0] = 23
        }
        assert!(k::ce_at(&mut row, 2, 0).unwrap());
        if row[4] != 2 {
            return self;
        }
        Self::Reader {
            site,
            cause: Box::new(self),
        }
    }
    pub fn constraint(&self) -> Option<&'static str> {
        let (e, text) = self.project();
        text.get(..k::ce_constraint(e[0] as u32, text.as_bytes()).unwrap() as usize)
    }
    pub fn refused(&self) -> bool {
        let (e, _) = self.project();
        k::ce_refused(if e.len() == 4 { e[0] as u32 } else { 0 }).unwrap()
    }
    fn show(&self, p: &Plan, request: bool) -> String {
        let (mut e, t) = self.project();
        let debug = k::ce_debug_context(&e, request).unwrap();
        let mut names = Vec::new();
        for row in e[4..].chunks_exact_mut(4) {
            let name = match row[0] {
                1 => p.str(p.derives[table_index(row[1], p.derives.len())].name),
                3 => p.str(p.resources[table_index(row[1], p.resources.len())].name),
                _ => "",
            };
            row[2] = names.len() as u64;
            row[3] = name.len() as u64;
            names.extend(name.as_bytes());
            if debug {
                break;
            }
        }
        if overflow_checks() {
            assert!(
                !k::ce_argument_overflow(&e, request).unwrap(),
                "attempt to add with overflow"
            );
        }
        let text = if e[0] == 23 && !debug {
            p.str(p.slots[table_index(e[1], p.slots.len())].name)
        } else {
            t
        };
        output(|dst| k::ce_chain(&e, &names, text.as_bytes(), request, dst).unwrap()).unwrap()
    }
    pub fn request_message(&self, p: &Plan) -> String {
        self.show(p, true)
    }
    pub fn message(&self, p: &Plan) -> String {
        self.show(p, false)
    }
}

// Observe the guard before Rust slice indexing could panic on its own.
#[test]
fn audit_access_guard() {
    assert_eq!(table_index(0, 1), 0);
    for (id, len) in [(1, 1), (1u64 << 32, 1), (u64::MAX, 0)] {
        assert!(
            std::panic::catch_unwind(|| table_index(id, len)).is_err(),
            "missing access refusal"
        );
    }
}
// Audit round 3, R4: Debug of the public trap and site types is printed by
// K (ce_debug, ce_debug_site), and {:#?} by ce_debug_pretty. Formatter
// flags other than `#` (width, precision, {:x?}) are not applied.
fn debug_text(f: &mut core::fmt::Formatter<'_>, s: String) -> core::fmt::Result {
    if f.alternate() {
        f.write_str(&output(|dst| k::ce_debug_pretty(s.as_bytes(), dst).unwrap()).unwrap())
    } else {
        f.write_str(&s)
    }
}
impl core::fmt::Debug for Trap {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let (e, text) = self.project();
        debug_text(f, output(|dst| k::ce_debug(&e, text.as_bytes(), dst).unwrap()).unwrap())
    }
}
impl core::fmt::Debug for ReadSite {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let [tag, id] = read_words(self);
        debug_text(f, output(|dst| k::ce_debug_site(tag, id, dst).unwrap()).unwrap())
    }
}
impl core::fmt::Debug for QuestionSite {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let (tag, id) = question_tag(*self);
        debug_text(f, output(|dst| k::ce_debug_site(tag + 4, id, dst).unwrap()).unwrap())
    }
}
// PartialEq of the same types compares their K projections in K.
fn read_words(s: &ReadSite) -> [u64; 2] {
    match s {
        ReadSite::Derive(d) => [1, d.0 as u64],
        ReadSite::Binding(b) => [2, b.0 as u64],
        ReadSite::Resource(i) => [3, *i as u64],
        ReadSite::Region(i) => [4, *i as u64],
    }
}
impl PartialEq for Trap {
    fn eq(&self, other: &Self) -> bool {
        let (a, at) = self.project();
        let (b, bt) = other.project();
        k::ce_same_trap(&a, &b, at.as_bytes(), bt.as_bytes()).unwrap()
    }
}
impl PartialEq for ReadSite {
    fn eq(&self, other: &Self) -> bool {
        k::ce_same_trap(&read_words(self), &read_words(other), b"", b"").unwrap()
    }
}
impl PartialEq for QuestionSite {
    fn eq(&self, other: &Self) -> bool {
        let (a, x) = question_tag(*self);
        let (b, y) = question_tag(*other);
        k::ce_same_trap(&[a, x], &[b, y], b"", b"").unwrap()
    }
}
