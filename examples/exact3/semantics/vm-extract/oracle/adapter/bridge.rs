// Included after the unchanged public type and trait declarations.
#[allow(dead_code, unused_imports)]
mod generated {
    include!(env!("VM_BINDINGS"));
}
type Packet = [u64; 11];
// Only the caller can hold a concrete V or E. K enumerates the live
// handles at safe points. Reuse vacated slots without moving live ones.
struct Handles<T> {
    slots: Vec<Option<T>>,
    free: Vec<usize>,
}
impl<T> Handles<T> {
    fn new() -> Self {
        Self {
            slots: Vec::new(),
            free: Vec::new(),
        }
    }
    fn save(&mut self, value: T) -> u64 {
        if let Some(i) = self.free.pop() {
            self.slots[i] = Some(value);
            i as u64
        } else {
            self.slots.push(Some(value));
            (self.slots.len() - 1) as u64
        }
    }
    fn get(&self, i: u64) -> &T {
        self.slots[i as usize].as_ref().expect("live VM handle")
    }
    fn sweep(&mut self, live: &[bool]) -> usize {
        for (i, slot) in self.slots.iter_mut().enumerate() {
            if !live[i] && slot.take().is_some() {
                self.free.push(i);
            }
        }
        self.slots.len() - self.free.len()
    }
    fn count(&self) -> usize {
        self.slots.len() - self.free.len()
    }
}

struct Bridge<V, E> {
    session: generated::host::Session,
    values: Handles<V>,
    extents: Handles<E>,
    collect_at: usize,
    trace: Option<Vec<u8>>,
}
fn prefix(bytes: &mut Vec<u8>, p: &Packet) {
    let n = p.iter().rposition(|v| *v != 0).map_or(0, |i| i + 1);
    bytes.push(n as u8);
    for word in &p[..n] {
        bytes.extend(word.to_le_bytes())
    }
}
fn packet(words: &[u64]) -> Packet {
    let mut p = [0; 11];
    p[..words.len()].copy_from_slice(words);
    p
}
fn instruction(i: Instruction, p: &mut Packet) {
    p[2] = i.pc as u64;
    p[3] = i.op as u64;
    p[4..7].copy_from_slice(&i.args);
    p[7] = i.number.to_bits();
}
impl<V, E> Bridge<V, E> {
    fn new() -> Self {
        let mut session = generated::host::Session::new(1).unwrap();
        session.create(0).unwrap();
        Self {
            session,
            values: Handles::new(),
            extents: Handles::new(),
            collect_at: 32,
            trace: std::env::var_os("VM_TRACE").map(|_| vec![]),
        }
    }
    fn exchange(&mut self, mut p: Packet) -> (u32, Packet) {
        let input = p;
        let tag = self.session.exchange(0, &mut p).expect("K session");
        assert_ne!(tag, 5, "session storage refused");
        if let Some(bytes) = &mut self.trace {
            let start = bytes.len();
            prefix(bytes, &input);
            let mid = bytes.len();
            prefix(bytes, &p);
            let n = bytes.remove(mid);
            bytes.splice(start + 1..start + 1, [n, tag as u8]);
        }
        if (tag == 30 || (tag == 10 && p[5] == 1))
            && self.values.count() + self.extents.count() >= self.collect_at
        {
            self.collect();
        }
        (tag, p)
    }
    fn collect(&mut self) {
        let mut values = vec![false; self.values.slots.len()];
        let mut extents = vec![false; self.extents.slots.len()];
        for i in 0.. {
            let row = self.image(&[15, i]);
            if row[0] == 0 {
                break;
            }
            for &id in &row[1..=row[0] as usize] {
                values[id as usize] = true;
            }
            if row[9] != 0 {
                extents[row[10] as usize] = true;
            }
        }
        let live = self.values.sweep(&values) + self.extents.sweep(&extents);
        self.collect_at = 32.max(live.saturating_mul(2));
    }
    fn image(&mut self, words: &[u64]) -> Packet {
        let (tag, p) = self.exchange(packet(words));
        assert_eq!(tag, 6);
        p
    }
    fn save(&mut self, v: V) -> u64 {
        self.values.save(v)
    }
    fn extent(&mut self, e: E) -> u64 {
        self.extents.save(e)
    }
    fn load(&self, i: u64) -> &V {
        self.values.get(i)
    }
    fn finish(self) {
        if std::env::var_os("VM_MEASURE_HANDLES").is_some() {
            eprintln!(
                "handle slots {} {}",
                self.values.slots.len(),
                self.extents.slots.len()
            );
        }
        if let Some(bytes) = self.trace {
            use std::io::Write;
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(std::env::var_os("VM_TRACE").unwrap())
                .unwrap();
            file.write_all(&u32::try_from(bytes.len()).unwrap().to_le_bytes())
                .unwrap();
            file.write_all(&bytes).unwrap();
        }
    }
}
impl<V, E> Machine<V, E> {
    pub fn new() -> Self {
        let mut b = Bridge::<V, E>::new();
        let p = b.image(&[10]);
        b.finish();
        assert_eq!(&p[1..6], &[0; 5]);
        Self {
            pos: p[0] as usize,
            stack: Vec::new(),
            locals: Vec::new(),
            callbacks: Vec::new(),
        }
    }
}
impl<V, E> Default for Machine<V, E> {
    fn default() -> Self {
        Self::new()
    }
}
fn num(n: u64) -> Num {
    use Num::*;
    [Add, Sub, Mul, Div, Rem, Lt, Le, Gt, Ge][n as usize]
}
fn kind<V: Val>(v: &V) -> (u64, u64) {
    match v.kind() {
        Kind::Number(x) => (0, x.to_bits()),
        Kind::Bool(b) => (1, b as u64),
        Kind::Str => (2, 0),
        Kind::Unit => (3, 0),
        Kind::None => (4, 0),
        Kind::Some(_) => (5, 1),
        Kind::List(xs) => (6, xs.len() as u64),
        Kind::Record(xs) => (7, xs.len() as u64),
    }
}
impl<V: Val, E: Copy> Bridge<V, E> {
    fn put_all(&mut self, cmd: u64, vs: Vec<V>) {
        for v in vs {
            let id = self.save(v);
            self.image(&[cmd, id]);
        }
    }
    fn import(&mut self, m: &mut Machine<V, E>) {
        for f in m.callbacks.drain(..) {
            self.put_all(1, f.caller);
            let list = self.save(f.list);
            let e = self.extent(f.extent);
            self.image(&[
                4,
                f.pc as u64,
                f.filter as u64,
                f.start as u64,
                f.end as u64,
                list,
                f.len as u64,
                f.next as u64,
                e,
                f.locals as u64,
            ]);
            self.put_all(3, f.out);
        }
        self.put_all(1, core::mem::take(&mut m.stack));
        self.put_all(2, core::mem::take(&mut m.locals));
    }
    fn read(&mut self, cmd: u64, start: u64, end: u64) -> Vec<V> {
        (start..end)
            .map(|i| {
                let id = self.image(&[cmd, i])[0];
                self.load(id).clone()
            })
            .collect()
    }
    fn export(&mut self, m: &mut Machine<V, E>) {
        let p = self.image(&[10]);
        m.pos = p[0] as usize;
        m.stack = self.read(11, p[1], p[2]);
        m.locals = self.read(12, 0, p[3]);
        for i in 0..p[4] {
            let f = self.image(&[14, i]);
            m.callbacks.push(Callback {
                pc: f[0] as usize,
                filter: f[1] != 0,
                start: f[2] as usize,
                end: f[3] as usize,
                list: self.load(f[4]).clone(),
                len: f[5] as usize,
                next: f[6] as usize,
                extent: *self.extents.get(f[7]),
                locals: f[8] as usize,
                caller: self.read(11, f[9] & 0xffff_ffff, f[9] >> 32),
                out: self.read(13, f[10] & 0xffff_ffff, f[10] >> 32),
            });
        }
    }
    fn value(&mut self, tag: u32, p: Packet) -> Packet {
        let [a, b, c, ..] = p;
        let mut q = [0; 11];
        let x = f64::from_bits(a);
        let y = f64::from_bits(b);
        q[1] = match tag {
            10 => {
                let (k, v) = kind(self.load(a));
                q[2] = v;
                k
            }
            11 => self.save(match self.load(a).kind() {
                Kind::Some(v) => v.clone(),
                Kind::Record(v) | Kind::List(v) => v[b as usize].clone(),
                _ => unreachable!(),
            }),
            12 => self.save(V::number(x)),
            13 => self.save(V::index(a as usize)),
            14 => self.save(V::boolean(a != 0)),
            15 => self.save(V::unit()),
            16 => self.save(V::none()),
            17 => self.save(V::num(num(c), x, y)),
            18 => self.save(V::negate(x)),
            19 => V::num_eq(x, y) as u64,
            20 => V::str_eq(self.load(a), self.load(b)) as u64,
            21 => match V::concat(self.load(a), self.load(b)) {
                Some(v) => {
                    q[2] = self.save(v);
                    1
                }
                None => 0,
            },
            22 => V::str_cmp(num(c), self.load(a), self.load(b)) as u64,
            _ => panic!("unknown Val request {tag}"),
        };
        q
    }
    fn host<H: Host<V, Extent = E>>(
        &mut self,
        h: &mut H,
        tag: u32,
        p: Packet,
    ) -> Result<Packet, Trap> {
        let [a, b, c, pc, op, start, at, ..] = p;
        let pc = pc as usize;
        let op = Opcode::ALL[op as usize];
        let mut q = [0; 11];
        q[1] = match tag {
            30 => match h.fetch(a as usize)? {
                None => 0,
                Some((i, n)) => {
                    instruction(i, &mut q);
                    q[8] = n as u64;
                    1
                }
            },
            31 => h.code_len() as u64,
            32 => self.save(h.string(a, pc)?),
            33 => self.save(h.load_slot(a, pc)?),
            34 => self.save(h.load_derive(a, pc)?),
            35 => self.save(h.load_resource(a, pc)?),
            36 => self.save(h.load_param(a, pc)?),
            37 => self.save(h.load_frame(op, a, pc)?),
            38 => h.resource_flag(op, a, pc)? as u64,
            39 => self.save(h.resource_failure(a, pc)?),
            40 => self.save(h.mutation_failure(a, pc)?),
            41 => h.mutation_failed(a) as u64,
            42 => h.pending_mutation(a) as u64,
            43 => self.save(h.some(self.load(a).clone(), pc)?),
            44 => {
                let vs = self.read(11, start, start + c);
                self.save(h.list(vs, pc)?)
            }
            45 => h.record_len(a, pc)? as u64,
            46 => {
                let vs = self.read(11, start, start + c);
                self.save(h.record(a, vs, pc)?)
            }
            47 => {
                let vs = self.read(11, start, start + c);
                self.save(h.native_props(vs, pc)?)
            }
            48 => h.arity(a, pc)? as u64,
            49 => {
                let vs = self.read(11, start, start + b);
                self.save(h.call(a, &vs, at as usize, pc)?)
            }
            50 => h.may_write(a) as u64,
            51 => {
                h.store(a, self.load(b).clone(), pc)?;
                0
            }
            52 => {
                h.command(a, self.read(11, start, start + c));
                0
            }
            53 => h.mutation_slot(a, pc)?,
            54 => {
                h.send(a, b, self.read(11, start, start + c));
                0
            }
            55 => {
                h.refresh(a);
                0
            }
            56 => {
                h.steps(a as usize, pc)?;
                0
            }
            57 => self.extent(h.extent()),
            58 => self.extent(h.kept(*self.extents.get(a), self.load(b), pc)?),
            59 => {
                let vs = self.read(13, b, b + c);
                self.save(h.collected(vs, *self.extents.get(a)))
            }
            _ => panic!("unknown Host request {tag}"),
        };
        Ok(q)
    }
}
fn trap(p: Packet) -> Trap {
    use Trap::*;
    let pc = p[1] as usize;
    let arg = p[2];
    match p[0] {
        1 => MissingCapability {
            pc,
            capability: "resource pagination",
        },
        2 => StackUnderflow { pc },
        3 => TypeMismatch {
            pc,
            op: Opcode::ALL[arg as usize],
        },
        4 => UnwrapNone { pc },
        5 => BadField {
            pc,
            index: arg as u16,
        },
        6 => BadScope {
            pc,
            depth: arg as u16,
        },
        7 => Arity {
            pc,
            expected: arg as usize,
        },
        8 => WriteNotDeclared {
            pc,
            slot: arg as u32,
        },
        9 => BadJump {
            pc,
            target: arg as u32,
        },
        10 => Malformed { pc },
        11 => NoResult,
        12 => StringTooLong { pc },
        _ => panic!("unknown VM error {p:?}"),
    }
}
fn drive<V: Val, H: Host<V>>(
    h: &mut H,
    m: &mut Machine<V, H::Extent>,
    mut msg: Packet,
) -> Result<Option<V>, Trap> {
    let mut b = Bridge::new();
    b.import(m);
    msg[1] = m.pos as u64;
    let mut error = None;
    let result = loop {
        let (tag, p) = b.exchange(msg);
        msg = match tag {
            0 => break Ok(None),
            1 => break Ok(Some(b.load(p[0]).clone())),
            3 => break Err(trap(p)),
            4 => break Err(error.take().unwrap()),
            10..=22 => b.value(tag, p),
            _ => match b.host(h, tag, p) {
                Ok(q) => q,
                Err(t) => {
                    error = Some(t);
                    packet(&[9])
                }
            },
        };
    };
    b.export(m);
    b.finish();
    result
}
pub fn exec<V: Val, H: Host<V>>(
    host: &mut H,
    m: &mut Machine<V, H::Extent>,
    ins: Instruction,
) -> Result<Option<V>, Trap> {
    let mut p = packet(&[5]);
    instruction(ins, &mut p);
    drive(host, m, p)
}
pub fn step<V: Val, H: Host<V>>(
    host: &mut H,
    m: &mut Machine<V, H::Extent>,
) -> Result<Option<V>, Trap> {
    drive(host, m, packet(&[6]))
}
pub fn run<V: Val, H: Host<V>>(host: &mut H, m: &mut Machine<V, H::Extent>) -> Result<V, Trap> {
    Ok(drive(host, m, packet(&[7]))?.unwrap())
}
fn compare<V: Val>(values: Vec<V>, slices: Option<[&[V]; 2]>) -> Option<bool> {
    let mut b = Bridge::<V, ()>::new();
    for v in values {
        b.save(v);
    }
    let mut msg = match slices {
        Some([xs, ys]) => packet(&[8, xs.len() as u64, ys.len() as u64, 1]),
        None => packet(&[8, 0, 1]),
    };
    loop {
        let (tag, p) = b.exchange(msg);
        if tag == 2 {
            b.finish();
            return match p[0] {
                0 => Some(false),
                1 => Some(true),
                2 => None,
                _ => unreachable!(),
            };
        }
        msg = if tag == 23 {
            let root = slices.unwrap()[p[0] as usize];
            packet(&[0, b.save(root[p[1] as usize].clone())])
        } else {
            b.value(tag, p)
        };
    }
}
pub fn equal<V: Val>(a: &V, b: &V) -> Option<bool> {
    compare(vec![a.clone(), b.clone()], None)
}
pub fn equal_items<V: Val>(xs: &[V], ys: &[V]) -> Option<bool> {
    compare(vec![], Some([xs, ys]))
}
