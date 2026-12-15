mod k {
    include!(concat!(env!("S"), "/out/ce.rs"));
}
fn dec(s: &mut &[u8]) -> Value {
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
        5 => Value::some(dec(s)),
        _ => {
            let n = u32::from_le_bytes(take(s, 4).try_into().unwrap()) as usize;
            if t == 2 {
                return Value::str(std::str::from_utf8(take(s, n)).unwrap());
            }
            let xs = (0..n).map(|_| dec(s)).collect();
            match t {
                13 => Value::record(xs),
                14 => Value::list(xs),
                _ => panic!("invalid K result"),
            }
        }
    }
}
const BAD: u32 = u32::MAX;
fn output(mut call: impl FnMut(&mut [u8]) -> u32) -> Result<String, u32> {
    let mut buf = vec![0; 256];
    loop {
        let n = call(&mut buf);
        if n == BAD - 2 {
            buf.resize(buf.len() * 2, 0);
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
    *out = output(|dst| k::ce_untyped(&bytes, out.as_bytes(), dst).unwrap()).unwrap()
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
impl Trap {
    pub fn asking(self, site: QuestionSite) -> Self {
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
    for _ in 0..width {
        bytes.push(r.u8().map_err(|_| err.clone())?)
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
    pub plan: &'a Plan,
    pub scope: &'a mut dyn Scope,
}
type Handler = fn(&mut Frame<'_>, &Step) -> Result<(), Trap>;
#[derive(Clone)]
pub struct Step {
    pub run: Handler,
    pub pc: usize,
    pub operand: u64,
    head: u64,
}
fn linked(_: &mut Frame<'_>, _: &Step) -> Result<(), Trap> {
    unreachable!("lowered step executed by K")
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
            run: linked,
            pc: (p[0] >> 32) as usize,
            operand: p[1],
            head: p[0],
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
    let mut state = [0; 17];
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
        let mut words = [self.head, self.operand];
        assert!(k::ce_projected_length(slot.0, index, &mut words).unwrap());
        [self.head, self.operand] = words;
        self.run = linked;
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
    execute(steps, p, scope, &[], &mut [0; 17], code, markers, &mut at)
}
fn execute(
    steps: &[Step],
    p: &Plan,
    scope: &mut dyn Scope,
    locals: &[Value],
    state: &mut [u64; 17],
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
    if let Some(r)=scope.routes(){plan.extend(table_bytes(r))}
    let mut code = vec![];
    for s in steps {
        let head = if std::ptr::fn_addr_eq(s.run, linked as Handler) {
            s.head as u32
        } else {
            61
        };
        code.extend([(s.pc as u64) << 32 | head as u64, s.operand])
    }
    assert_eq!(k::ce_mark_steps(&mut code, wire, markers).unwrap(), 0);
    state[1] = steps.len() as u64;

    let mut mem = vec![0; 1 << 19];
    let mut h = vec![0; 1 << 24];
    let mut tmp = vec![0; 1 << 22];
    let mut aux = vec![0; 1 << 19];
    let mut text = vec![0; 1 << 20];
    let mut schema = vec![0; 1 << 20];
    let mut reply = seq(locals);
    loop {
        let tag = k::ce_drive(
            &code,
            &plan,
            &reply,
            state,
            &mut mem,
            &mut h,
            &mut tmp,
            &mut aux,
            &mut text,
            &mut schema,
        )
        .unwrap();
        let pc = state[10] as usize;
        let op = state[11] as u8;
        let arg = state[12] as u32;
        let read = |i: usize| dec(&mut &h[mem[i] as usize..]);
        let off = state[3] as usize;
        let args = |n: usize| (off..off + n).map(read).collect::<Vec<_>>();
        let operand = || steps[state[7] as usize - 1].operand;
        let cut = |scope: &dyn Scope, owner: Option<exact_plan::ArmsId>| {
            scope
                .cut(owner.map(|id| p.arm(id).region.0))
                .map(u32::from)
                .unwrap_or(BAD)
        };
        reply = val(&match tag {
            0 => return Ok(dec(&mut &h[arg as usize..state[13] as usize])),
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
                        let mut child = [0; 17];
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
                &args(operand() as usize),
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
                let values = (mem.len() / 4..state[5] as usize)
                    .map(read)
                    .collect::<Vec<_>>();
                let made = at(arg as usize, scope, &values, tag == 163)?;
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
            165|166=>{
                if tag==165{
                    let msg=dec(&mut &tmp[..arg as usize]);
                    let id=(code[(state[7]as usize-1)*2]>>8)&255;
                    let intent=["open","push","replace","back","select","go","reset"][(id-8) as usize];
                    scope.refuse(intent,msg.as_str().unwrap())
                }else{scope.note_route_reset()}
                reply.clear();continue
            }
            161 => {
                let s = &steps[state[7] as usize - 1];
                (s.run)(&mut Frame { plan: p, scope }, s)?;
                reply.clear();
                continue;
            }
            e => return Err(trap(e, pc, op, arg)),
        });
    }
}
