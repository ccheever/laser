//! @ref LLP 0046.044.001#exact-indexed-access — propose an inductive
//! fact set at each instruction. Lean checks implications on the words.
use super::super::super::isa::{C, FLAGS, Op, Test, Z};
use super::super::expected;
use super::{Base, Clock, Region, Result, Site, Source, flow, lifetime};
use std::collections::{BTreeSet, VecDeque};
use std::fmt::Write;

#[derive(Clone, Copy, PartialEq, Eq, Ord, PartialOrd)]
struct Table {
    root: usize,
    cap: usize,
    bytes: u64,
    bits: u32,
}

// @ref LLP 0046.044.006#review-revision — the entry scan and
// the proof are rendered together from one immutable field selection.
#[derive(Clone, Copy, PartialEq, Eq, Ord, PartialOrd)]
struct Column {
    table: Table,
    lane: u32,
}

impl std::fmt::Display for Column {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Table {
            root,
            cap,
            bytes,
            bits,
        } = self.table;
        write!(f, "⟨⟨{root},{cap},{bytes},{bits}⟩,{}⟩", self.lane)
    }
}

fn columns(g: &Region, tables: &BTreeSet<Table>) -> Result<Vec<Column>> {
    let mut out = Vec::new();
    for requested in &g.columns {
        let mut matching = tables.iter().filter(|t| {
            t.bytes == 4
                && t.bits == requested.bits
                && !g.params[requested.arg].edit
                && g.bindings.iter().any(|&(r, src)| {
                    r == t.root && matches!(src,Source::Address(i,None) if i==requested.arg)
                })
                && g.bindings.iter().any(|&(r, src)| {
                    r == t.cap && matches!(src,Source::Length(i,1) if i==requested.arg)
                })
        });
        let Some(&table) = matching.next() else {
            return Err("no grouped table for requested entry field".into());
        };
        if matching.next().is_some()
            || g.code
                .iter()
                .any(|i| matches!(i.op, Op::Add(_,a,_,shift) if a==table.root && shift!=2))
        {
            return Err("entry fields need one root and exact u32 scale".into());
        }
        out.push(Column {
            table,
            lane: requested.lane,
        });
    }
    Ok(out)
}

// @ref LLP 0046.044.001#complete-a-traversal-before-reloading-a-field
// The checker verifies progress and every use. The adapter verifies
// identity and extent without inspecting a single element.
#[derive(Clone, Copy, PartialEq, Eq, Ord, PartialOrd)]
struct Loan {
    scan: usize,
    reader: usize,
    clock: usize,
    init: usize,
    stride: i64,
    cap: usize,
    bits: u32,
    arg: usize,
}
impl std::fmt::Display for Loan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            scan,
            reader,
            clock,
            init,
            stride,
            cap,
            bits,
            ..
        } = self;
        write!(f, "⟨{scan},{reader},{clock},{init},{stride},{cap},{bits}⟩")
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Ord, PartialOrd)]
enum Fact {
    Optional(usize, Column),
    Maximum(usize),
    Stepped(usize),
    Copied(usize),
    Narrow(usize),
    Compared(usize, usize),
    Below(usize, usize),
    Block(usize, Table),
    ZeroBit(usize, u32),
    Scanned(Loan),
    Pending(Loan, usize),
    Tested(Loan),
    Complete(Loan),
}
use Fact::*;
type Facts = BTreeSet<Fact>;

fn touches(writes: u64, r: usize) -> bool {
    writes & (1 << r) != 0
}

struct Inputs {
    tables: Vec<Table>,
    columns: Vec<Column>,
    indexes: u64,
    loans: Vec<Loan>,
    copies: Vec<(usize, usize)>,
    walks: Vec<(usize, Table)>,
}

impl Inputs {
    fn find(g: &Region, cs: &[Clock], sites: &[Site], bases: &[Base]) -> Result<Self> {
        let mut tables = BTreeSet::new();
        let mut indexes = 0;
        let mut changed = 0;
        let mut walks = Vec::new();
        let mut active = 0;
        for (pc, s) in g.code.iter().enumerate() {
            let writes = flow::effects(s.op, 0).1;
            if !matches!(s.op,Op::Lsr(d,a,0) if d==a) {
                changed |= writes;
            }
            if !(matches!(s.op, Op::Move(..))
                && g.code.get(pc + 1).is_some_and(|i| matches!(i.op, Op::Ret)))
            {
                active |= writes;
            }
        }
        let copies = bases
            .iter()
            .filter_map(|b| b.copy.map(|pc| (b.reg, pc)))
            .collect::<Vec<_>>();
        for (pc, origin) in expected::origins(g)?.into_iter().enumerate() {
            let Some(address) = origin else { continue };
            let (root, index) = match g.code[pc].op {
                Op::Memory(_) => continue,
                Op::AddImm(d, _, 0) if copies.contains(&(d, pc)) => continue,
                Op::Add(_, root, index, _) => (root, index),
                _ => return Err(format!("unsupported cursor formation at +{}", 4 * pc)),
            };
            if touches(active, root)
                || !g.bindings.iter().any(|&(r, b)| {
                    r == root && matches!(b,Source::Address(i,None) if i==address.arg)
                })
            {
                return Err(format!("expected fixed base at +{}", 4 * pc));
            }
            indexes |= 1 << index;
            // @ref LLP 0046.044.009#revision — one extent and scale
            // per projected root. No ordinary table may replace it.
            if let Some(r) = g.rows.iter().find(|r| r.arg == address.arg) {
                if r.root != root || touches(changed, r.cap) {
                    return Err("unstable projected table".into());
                }
                let t = Table {
                    root,
                    cap: r.cap,
                    bytes: r.bytes as u64,
                    bits: r.bits,
                };
                tables.insert(t);
                if cs.iter().any(|c| {
                    c.live(pc)
                        && c.dest == index
                        && c.input == r.cap
                        && c.init.is_some()
                        && c.mask == 0
                        && c.form != super::Form::Wide
                }) {
                    walks.push((pc, t));
                }
                continue;
            }
            for c in cs {
                if c.live(pc)
                    && c.dest == index
                    && c.init.is_some()
                    && c.mask == 0
                    && c.form != super::Form::Wide
                    && !touches(changed, c.input)
                    && g.bindings.iter().any(|&(r, src)| {
                        r == c.input
                            && matches!(src,Source::Length(arg,1) if arg==address.arg ||
                            equal_lengths(g,r,address.arg))
                    })
                {
                    let bytes = g.params[address.arg].bytes as u64;
                    let bits = group_bits(g, root, address.arg, bytes);
                    let t = Table {
                        root,
                        cap: c.input,
                        bytes,
                        bits,
                    };
                    walks.push((pc, t));
                    tables.insert(t);
                }
            }
            for &(cap, source) in &g.bindings {
                if let Source::Length(i, divisor) = source
                    && i == address.arg
                    && !touches(changed, cap)
                {
                    let bytes = g.params[i].bytes as u64 * u64::from(divisor);
                    let bits = group_bits(g, root, address.arg, bytes);
                    tables.insert(Table {
                        root,
                        cap,
                        bytes,
                        bits,
                    });
                }
            }
        }
        let loans = loans(g, cs, sites, &tables, bases);
        // A validator need not use the consumer's temporary.
        for i in &g.code {
            if let Op::Cmp(r, k) = i.op
                && loans.iter().any(|l| l.cap == k)
            {
                indexes |= 1 << r;
            }
        }
        Ok(Self {
            columns: columns(g, &tables)?,
            tables: tables.into_iter().collect(),
            loans,
            copies,
            indexes,
            walks,
        })
    }

    fn through(&self, before: &Facts, op: Op, pc: usize, to: usize, s: &Site) -> Facts {
        let writes = flow::effects(op, 0).1;
        let mut after = before.clone();
        after.retain(|&f| match f {
            Copied(_) | Complete(_) => true,
            Optional(r, _) => !touches(writes, r),
            Maximum(r) => !touches(writes, r) && writes & FLAGS == 0,
            Scanned(l) => !touches(writes, l.scan) && s.dec != l.clock,
            Pending(l, r) => !touches(writes, l.scan) && !touches(writes, r) && s.dec != l.clock,
            Tested(_) => false,
            Stepped(r) | Narrow(r) | Block(r, _) | ZeroBit(r, _) => !touches(writes, r),
            Compared(a, k) => writes & FLAGS == 0 && !touches(writes, a) && !touches(writes, k),
            Below(a, k) => !touches(writes, a) && !touches(writes, k),
        });
        if s.dec != super::NONE
            && let Op::Sub(d, ..) | Op::AddImm(d, ..) = op
            && touches(self.indexes, d)
        {
            after.insert(Stepped(d));
        }
        if let Op::Add(d, ..) = op {
            for &(at, t) in &self.walks {
                if at == pc {
                    after.insert(Block(d, t));
                }
            }
        }
        for &(reg, start) in &self.copies {
            if pc == start {
                after.insert(Copied(reg));
            }
        }
        for &l in &self.loans {
            l.send(before, op, pc, to, s, &mut after);
        }
        match op {
            Op::Cmn(r, 1) if before.iter().any(|f| matches!(*f,Optional(a,_) if a==r)) => {
                after.insert(Maximum(r));
            }
            Op::Branch(Test::Bit(Z, true), target) if target != pc + 1 && to == pc + 1 => {
                for &f in before {
                    if let Optional(r, c) = f
                        && before.contains(&Maximum(r))
                    {
                        after.insert(Below(r, c.table.cap));
                        after.extend((0..c.table.bits).map(|b| ZeroBit(r, b)));
                    }
                }
            }
            Op::Branch(Test::BitZero(r, b, false), target)
                if target != to && b < 2 && touches(self.indexes, r) =>
            {
                after.insert(ZeroBit(r, b));
            }
            Op::Lsr(r, ..) if touches(self.indexes, r) => {
                after.insert(Narrow(r));
            }
            Op::Memory(m) if m.load && m.bytes <= 4 => {
                for r in [Some(m.a), m.b].into_iter().flatten() {
                    if touches(self.indexes, r) {
                        after.insert(Narrow(r));
                        if m.bytes == 4 && !m.updates() {
                            let lane_offset = m.offset() + if m.a == r { 0 } else { 4 };
                            for &c in &self.columns {
                                if lane_offset == 4 * c.lane as i32
                                    && before.contains(&Block(m.base, c.table))
                                {
                                    after.insert(Optional(r, c));
                                }
                            }
                        }
                    }
                }
            }
            Op::Cmp(a, k) if touches(self.indexes, a) && self.tables.iter().any(|t| t.cap == k) => {
                after.insert(Compared(a, k));
            }
            Op::Branch(Test::Bit(C, sense), target)
                if target != pc + 1 && (to == target) != sense =>
            {
                // New evidence augments unrelated, still-valid bounds.
                for &f in before {
                    if let Compared(a, k) = f {
                        after.insert(Below(a, k));
                    }
                }
            }
            Op::Add(d, root, i, shift) if d != i && before.contains(&Narrow(i)) => {
                for &t in &self.tables {
                    if root == t.root
                        && 1u64 << shift <= t.bytes
                        && before.contains(&Below(i, t.cap))
                        && (0..t.bits).all(|b| before.contains(&ZeroBit(i, b)))
                    {
                        after.insert(Block(d, t));
                    }
                }
            }
            _ => (),
        }
        after
    }

    fn infer(&self, g: &Region, sites: &[Site]) -> Vec<Facts> {
        let mut facts = vec![None; sites.len()];
        facts[0] = Some(Facts::new());
        let mut todo = VecDeque::from([0]);
        while let Some(pc) = todo.pop_front() {
            for &(to, _) in &sites[pc].edges {
                let sent = self.through(
                    facts[pc].as_ref().unwrap(),
                    g.code[pc].op,
                    pc,
                    to,
                    &sites[pc],
                );
                if let Some(old) = facts[to].as_mut() {
                    let n = old.len();
                    old.retain(|f| sent.contains(f));
                    if old.len() == n {
                        continue;
                    }
                } else {
                    facts[to] = Some(sent)
                }
                todo.push_back(to)
            }
        }
        facts.into_iter().map(Option::unwrap_or_default).collect()
    }
}

pub(super) fn propose(
    g: &Region,
    sites: &[Site],
    cs: &[Clock],
    bases: &[Base],
    proof: &mut String,
    guard: &mut String,
) -> Result<()> {
    let inputs = Inputs::find(g, cs, sites, bases)?;
    proof.push_str("def indexing : Index := ⟨[");
    for &Table {
        root,
        cap,
        bytes,
        bits,
    } in &inputs.tables
    {
        let i = g
            .bindings
            .iter()
            .find_map(|&(r, s)| match s {
                Source::Address(i, None) if r == root => Some(i),
                _ => None,
            })
            .ok_or("missing fixed root")?;
        write!(proof, "⟨{root},{cap},{bytes},{bits}⟩,").unwrap();
        if bits != 0 {
            writeln!(
                guard,
                "if((uint32_t)frame.reg[{cap}][0]%{}u)return 35;",
                1u32 << bits
            )
            .unwrap();
        }
        writeln!(guard,"if(frame.reg[{root}][0]!=frame.bounds[{i}][0] || (uint32_t)frame.reg[{cap}][0]!=arg[{i}]/{bytes}ULL || (__int128)(uint32_t)frame.reg[{cap}][0]*{bytes}ULL>arg[{i}])return 34;").unwrap();
    }
    proof.push_str("],[\n");
    if inputs.indexes != 0 || !inputs.copies.is_empty() {
        for facts in inputs.infer(g, sites) {
            proof.push_str("  [");
            for f in facts {
                match f {
                    Optional(r, c) => write!(proof, ".optional {r} {c},"),
                    Maximum(r) => write!(proof, ".maximum {r},"),
                    Stepped(r) => write!(proof, ".stepped {r},"),
                    Copied(r) => write!(proof, ".copied {r},"),
                    Scanned(l) => write!(proof, ".scanned {l},"),
                    Pending(l, r) => write!(proof, ".pending {l} {r},"),
                    Complete(l) => write!(proof, ".complete {l},"),
                    Tested(l) => write!(proof, ".tested {l},"),
                    ZeroBit(r, b) => write!(proof, ".zeroBit {r} {b},"),
                    Narrow(r) => write!(proof, ".narrow {r},"),
                    Compared(a, k) => write!(proof, ".compared {a} {k},"),
                    Below(a, k) => write!(proof, ".below {a} {k},"),
                    Block(
                        r,
                        Table {
                            root,
                            cap,
                            bytes,
                            bits,
                        },
                    ) => {
                        write!(proof, ".block {r} ⟨{root},{cap},{bytes},{bits}⟩,")
                    }
                }
                .unwrap();
            }
            proof.push_str("],\n");
        }
    }
    proof.push_str("],[");
    for &l in &inputs.loans {
        let Loan {
            scan,
            reader,
            clock,
            stride,
            arg: i,
            ..
        } = l;
        write!(proof, "{l},").unwrap();
        let scan = lifetime::root_of(bases, scan)?;
        let reader = lifetime::root_of(bases, reader)?;
        // Copied cursors share one entry pointer. Two bindings must
        // each start at byte zero of the very same immutable argument.
        if scan != reader {
            writeln!(
                guard,
                "if(frame.reg[{scan}][0]!=frame.bounds[{i}][0])return 36;"
            )
            .unwrap();
        }
        writeln!(guard,"if(frame.reg[{reader}][0]!=frame.bounds[{i}][0] || (__int128)c{clock}*{stride}!=arg[{i}])return 36;").unwrap();
    }
    lifetime::copies(proof, bases);
    proof.push_str("],[");
    for (
        pc,
        Table {
            root,
            cap,
            bytes,
            bits,
        },
    ) in inputs.walks
    {
        write!(proof, "({pc},⟨{root},{cap},{bytes},{bits}⟩),").unwrap();
    }
    proof.push_str("],[");
    for col in &inputs.columns {
        write!(proof, "{col},").unwrap();
    }
    proof.push_str("]⟩\n");
    let mut groups = std::collections::BTreeMap::<_, Vec<u32>>::new();
    for (c, requested) in inputs.columns.iter().zip(&g.columns) {
        groups
            .entry((c.table, requested.arg))
            .or_default()
            .push(c.lane);
    }
    for (
        (
            Table {
                root, cap, bits, ..
            },
            arg,
        ),
        lanes,
    ) in groups
    {
        let stride = 1u32 << bits;
        let mask = stride - 1;
        // Frame limits and overlap were checked before entry.
        writeln!(guard, "{{ uint64_t count=(uint32_t)frame.reg[{cap}][0];").unwrap();
        writeln!(guard,"if((count&{mask}u) || count*4!=arg[{arg}] || frame.reg[{root}][0]!=frame.bounds[{arg}][0])return 37;").unwrap();
        // @ref LLP 0046.044.007#revision — keep the physical checks
        // above. Only a paired caller can supply the contents proof.
        if g.reuse.is_some() {
            guard.push_str("}\n");
            continue;
        }
        writeln!(
            guard,
            "for(uint64_t i=0;i<count;i+={stride}){{ uint32_t field;"
        )
        .unwrap();
        for lane in lanes {
            writeln!(
                guard,
                "memcpy(&field,(const void *)(uintptr_t)(frame.reg[{root}][0]+4*(i+{lane})),4);"
            )
            .unwrap();
            writeln!(
                guard,
                "if(field!=UINT32_MAX && (field>=count || (field&{mask}u)))return 37;"
            )
            .unwrap();
        }
        guard.push_str("  }}\n");
    }
    Ok(())
}

// @ref LLP 0046.044.003#revision — use only explicit equality
// exits as hints. The adapter checks the actual length of each view.
fn equal_lengths(g: &Region, cap: usize, arg: usize) -> bool {
    super::early(g).into_iter().any(|(kind, _, a, b)| {
        matches!(kind, super::Predicate::Unequal)
            && g.bindings.iter().any(|&(r, s)| {
                matches!(s,Source::Length(i,1) if i==arg)
                    && ((cap == a && b == r) || (cap == b && a == r))
            })
    })
}

fn group_bits(g: &Region, root: usize, arg: usize, bytes: u64) -> u32 {
    // @ref LLP 0046.044.009#record-prefix — physical reads set a
    // lower bound. A validated table may have an unread suffix.
    // A wider read still prevents an exact column match.
    let mut bits = g
        .columns
        .iter()
        .filter(|c| c.arg == arg && bytes == 4)
        .map(|c| c.bits)
        .max()
        .unwrap_or(0);
    for (pc, inst) in g.code.iter().enumerate() {
        let Op::Add(d, a, ..) = inst.op else { continue };
        if a != root {
            continue;
        }
        // Follow just this address until a definition replaces it.
        let mut seen = vec![false; g.code.len()];
        let mut work = vec![pc + 1];
        while let Some(at) = work.pop() {
            if at >= g.code.len() || seen[at] {
                continue;
            }
            seen[at] = true;
            let op = g.code[at].op;
            if let Op::Memory(m) = op
                && m.base == d
            {
                let high = m.size() as i64 + i64::from(m.offset());
                while bits < 2 && high > (bytes << bits) as i64 {
                    bits += 1;
                }
            }
            if !touches(flow::effects(op, 0).1, d) {
                work.extend(flow::successors(op, at).into_iter().map(|(_, to)| to));
            }
        }
    }
    bits
}

// Edit permission belongs to the parameter. Every binding and
// derived pointer for that argument shares it. expected::origins
// separately checks stores, and runner.c allocates distinct views.
fn loans(
    g: &Region,
    cs: &[Clock],
    sites: &[Site],
    tables: &BTreeSet<Table>,
    roots: &[Base],
) -> Vec<Loan> {
    let mut out = BTreeSet::new();
    for c in cs {
        if c.form != super::Form::Down {
            continue;
        }
        let Some(arg) = g.bindings.iter().find_map(|&(r, b)| match b {
            Source::Length(i, 1) if r == c.input && !g.params[i].edit && g.params[i].bytes == 4 => {
                Some(i)
            }
            _ => None,
        }) else {
            continue;
        };
        let Some(init) = c.init else { continue };
        if c.mask != 0 {
            continue;
        }
        let stride = i64::from(c.stride) * 4;
        let bases = roots
            .iter()
            .filter_map(|b| {
                g.bindings
                    .iter()
                    .any(|&(r, s)| r == b.root && matches!(s,Source::Address(i,None) if i==arg))
                    .then_some(b.reg)
            })
            .collect::<Vec<_>>();
        for &scan in &bases {
            if !sites[c.born..c.stop]
                .iter()
                .any(|s| s.base == scan && s.movement == stride)
                || sites[..c.born]
                    .iter()
                    .any(|s| s.base == scan && s.movement != 0)
            {
                continue;
            }
            for &reader in &bases {
                if scan == reader
                    || !sites[c.stop..].iter().any(|s| s.base == reader)
                    || sites
                        .iter()
                        .any(|s| s.base == reader && s.movement % stride != 0)
                {
                    continue;
                }
                for t in tables {
                    if g.code[c.born..c.stop]
                        .iter()
                        .any(|i| matches!(i.op,Op::Cmp(_,k) if k==t.cap))
                    {
                        out.insert(Loan {
                            scan,
                            reader,
                            clock: c.slot,
                            init,
                            stride,
                            cap: t.cap,
                            bits: t.bits,
                            arg,
                        });
                    }
                }
            }
        }
    }
    out.into_iter().collect()
}

impl Loan {
    fn send(self, before: &Facts, op: Op, pc: usize, to: usize, s: &Site, after: &mut Facts) {
        if pc == self.init {
            after.insert(Scanned(self));
        }
        match op {
            Op::Memory(m) if m.load && m.bytes == 4 => {
                if m.base == self.scan
                    && s.movement == self.stride
                    && m.offset() == 0
                    && before.contains(&Scanned(self))
                {
                    after.insert(Pending(self, m.a));
                }
                if m.base == self.reader && before.contains(&Complete(self)) {
                    for (i, r) in [Some(m.a), m.b].into_iter().flatten().enumerate() {
                        if (i64::from(m.offset()) + 4 * i as i64) % self.stride == 0 {
                            after.insert(Below(r, self.cap));
                            after.extend((0..self.bits).map(|b| ZeroBit(r, b)));
                        }
                    }
                }
            }
            Op::Sub(_, _, _, flags) if s.dec == self.clock => {
                for &f in before {
                    if let Pending(l, r) = f
                        && self == l
                        && before.contains(&Below(r, self.cap))
                        && (0..self.bits).all(|b| before.contains(&ZeroBit(r, b)))
                    {
                        after.insert(Scanned(self));
                        if flags {
                            after.insert(Tested(self));
                        }
                    }
                }
            }
            Op::Branch(Test::Bit(Z, z), target)
                if target != pc + 1 && (to == target) == z && before.contains(&Tested(self)) =>
            {
                after.insert(Complete(self));
            }
            Op::Branch(Test::Zero(..), _)
                if before.contains(&Scanned(self))
                    && s.edges
                        .iter()
                        .any(|&(other, gain)| other != to && gain & (1 << self.clock) != 0) =>
            {
                after.insert(Complete(self));
            }
            _ => (),
        }
    }
}
