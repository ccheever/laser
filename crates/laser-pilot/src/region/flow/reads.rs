//! @ref LLP 0047.010.001#revision — assertions about actual accesses,
//! independent of the facts used to admit those accesses.
use super::{Cell, Point, Region, Source, bit, isa};
use crate::region::{Labels, Op, Reg, Result, Width, register};
use std::fmt::Write;

const SNAPSHOT: u8 = 1;
const INDEX: u8 = 2;
const ADDRESS: u8 = 4;

struct Observation {
    write: bool,
    mark: usize,
    via: usize,
    site: usize,
    root: Reg,
    index: Reg,
    shift: u32,
    address: Reg,
    offset: usize,
    bytes: usize,
    lane: Option<(usize, usize)>,
}

fn decimal(s: &str) -> Result<u64> {
    s.parse::<u64>()
        .ok()
        .filter(|n| n.to_string() == s)
        .ok_or_else(|| format!("expected unsigned decimal, got {s}"))
}

fn resolve(
    g: &Region,
    graph: &[Point],
    labels: &Labels,
    s: &str,
    earlier: &[Observation],
) -> Result<Observation> {
    let parts = s.split_whitespace().collect::<Vec<_>>();
    let [
        kind,
        size,
        direction,
        expr,
        "via",
        add,
        "at",
        site,
        "since",
        start,
    ] = parts.as_slice()
    else {
        return Err("expected read BYTES from (or write BYTES to) view[xN*SCALE+OFFSET] via ADD at ACCESS since MARK".into());
    };
    let write = match (*kind, *direction) {
        ("read", "from") => false,
        ("write", "to") => true,
        _ => return Err("expected read ... from or write ... to".into()),
    };
    let pc = |label: &str| -> Result<usize> {
        let &i = labels
            .get(label)
            .ok_or_else(|| format!("unknown label {label}"))?;
        graph[i]
            .incoming
            .ok_or_else(|| format!("unreachable label {label}"))?;
        Ok(i)
    };
    let (mark, via, load) = (pc(start)?, pc(add)?, pc(site)?);
    if load == mark || earlier.iter().any(|r| r.site == load) {
        return Err(format!("empty or duplicate access at {site}"));
    }
    let (view, expr) = expr
        .strip_suffix(']')
        .and_then(|e| e.split_once('['))
        .ok_or("expected view[xN*SCALE+OFFSET]")?;
    let (name, rest) = expr.split_once('*').ok_or("expected index*SCALE")?;
    let (scale, off) = rest.split_once('+').unwrap_or((rest, "0"));
    let (bytes, scale, offset) = (decimal(size)?, decimal(scale)?, decimal(off)?);
    let (name, source) = name
        .split_once('@')
        .map_or((name, None), |(a, b)| (a, Some(b)));
    let (index, width) = register(name)?;
    if width != Width::X || !scale.is_power_of_two() {
        return Err("expected whole X index and power-of-two scale".into());
    }
    let shift = scale.trailing_zeros();
    let Op::Add(address, root, input, k) = g.code[via].op else {
        return Err(format!("expected indexed ADD at {add}"));
    };
    if index != input || k != shift {
        return Err(format!("expected {name} scaled by {scale} at {add}"));
    }
    if !g
        .bindings
        .iter()
        .any(|&(r, b)| r == root && matches!(b,Source::Address(i,None) if g.params[i].name==view))
    {
        return Err(format!("x{root} at {add} must be bound to base({view})"));
    }
    if write && !g.params.iter().any(|p| p.name == view && p.edit) {
        return Err(format!("write needs an editable slice {view}"));
    }
    if let Some(i) = graph.iter().position(|p| p.writes & bit(root) != 0) {
        return Err(format!(
            "root x{root} overwritten on line {}",
            g.code[i].line
        ));
    }
    let before = graph[via].incoming.unwrap();
    if !matches!(before.cell[index], Cell::Bits | Cell::Length(_))
        || before.low_only & bit(index) != 0
    {
        return Err(format!("expected fully defined scalar {name} at {add}"));
    }
    if !matches!(g.code[load].op,Op::Memory(m) if m.load!=write && m.base==address
        && !m.updates() && matches!(m.layout,isa::Layout::Plain(_))
        && m.size() as u64==bytes && u64::try_from(m.offset())==Ok(offset))
    {
        return Err(format!(
            "expected fixed {bytes}-byte {kind} at {site} from x{address}+{offset}"
        ));
    }
    let lane = if let Some(source) = source {
        let (label, part) = source
            .split_once('.')
            .ok_or("expected @label.0 or @label.1")?;
        let producer = pc(label)?;
        let part = match part {
            "0" => 0,
            "1" => 1,
            _ => return Err("expected pair lane 0 or 1".into()),
        };
        if !earlier
            .iter()
            .any(|r| !r.write && r.site == producer && r.mark == mark)
        {
            return Err(format!("need an earlier read at {label} since {start}"));
        }
        if !matches!(g.code[producer].op, Op::Memory(m) if m.bytes==4 && m.pair().is_some()
            && m.registers().nth(part)==Some(index))
        {
            return Err(format!("{source} must load w{index} from that W pair lane"));
        }
        Some((producer, part))
    } else {
        None
    };
    Ok(Observation {
        write,
        mark,
        via,
        site: load,
        root,
        index,
        shift,
        address,
        offset: offset as usize,
        bytes: bytes as usize,
        lane,
    })
}

impl Observation {
    fn step(&self, g: &Region, graph: &[Point], pc: usize, incoming: u8) -> u8 {
        let mut out = if pc == self.mark { SNAPSHOT } else { incoming };
        let writes = graph[pc].writes;
        if !self.write && store(g.code[pc].op) {
            out &= !SNAPSHOT;
        }
        if pc == self.via {
            let ready = self.lane.is_none() || out & INDEX != 0;
            out &= !(ADDRESS | INDEX);
            if ready {
                out |= ADDRESS;
            }
        } else {
            if pc == self.site || writes & bit(self.address) != 0 {
                out &= !ADDRESS;
            }
            if self.lane.is_some_and(|(source, _)| source == pc) {
                out |= INDEX;
            } else if writes & bit(self.index) != 0 {
                out &= !INDEX;
            }
        }
        out
    }
}

// @ref LLP 0047.010.001#the-prior-iteration — check all stores,
// including ones on a side path the author did not list.
struct Stores {
    start: usize,
    finish: usize,
    abort: Option<usize>,
    sites: Vec<usize>,
}

fn store(op: Op) -> bool {
    matches!(op,Op::Memory(m) if !m.load)
}

impl Stores {
    fn parse(g: &Region, graph: &[Point], labels: &Labels, s: &str) -> Result<Self> {
        let parts = s.split_whitespace().collect::<Vec<_>>();
        let [items, "from", a, "to", b, rest @ ..] = parts.as_slice() else {
            return Err("expected stores a,b from begin to end [except exit]".into());
        };
        let site = |name: &str, writer: bool| {
            let &pc = labels
                .get(name)
                .ok_or_else(|| format!("unknown label {name}"))?;
            if graph[pc].incoming.is_none() || store(g.code[pc].op) != writer {
                return Err(format!("unreachable or wrong instruction at {name}"));
            }
            Ok::<_, String>(pc)
        };
        let start = site(a, false)?;
        if matches!(g.code[start].op, Op::Ret) {
            return Err("stores cannot start at return".into());
        }
        let finish = site(b, false)?;
        let abort = match rest {
            [] => None,
            ["except", name] => {
                let pc = site(name, false)?;
                let stop = (pc..g.code.len())
                    .find(|&i| !matches!(g.code[i].op, Op::Move(..) | Op::Sub(_, _, _, false)));
                if !stop.is_some_and(|i| matches!(g.code[i].op, Op::Ret)) {
                    return Err("except must start a straight mov/sub/ret exit".into());
                }
                Some(pc)
            }
            _ => return Err("expected except label".into()),
        };
        if start == finish || abort == Some(start) || abort == Some(finish) {
            return Err("stores markers must be distinct".into());
        }
        let mut sites = vec![];
        for name in items.split(',') {
            let pc = site(name, true)?;
            if sites.len() >= 16 || sites.contains(&pc) {
                return Err("expected up to 16 distinct stores".into());
            }
            sites.push(pc);
        }
        Ok(Self {
            start,
            finish,
            abort,
            sites,
        })
    }

    // Zero is outside. Inside, n means the next event is store n
    // (one-based), or the closing marker after the last store.
    fn step(&self, pc: usize, op: Op, state: u8) -> Result<u8> {
        if pc == self.start {
            return if state == 0 {
                Ok(1)
            } else {
                Err("stores restarted before closing".into())
            };
        }
        if pc == self.finish {
            return if usize::from(state) == self.sites.len() + 1 {
                Ok(0)
            } else {
                Err("incomplete stores at closing marker".into())
            };
        }
        if self.abort == Some(pc) {
            return if state <= 1 {
                Ok(0)
            } else {
                Err("cannot abandon stores after an edit".into())
            };
        }
        if store(op) {
            if state == 0 || self.sites.get(usize::from(state) - 1) != Some(&pc) {
                return Err("unlisted or out-of-order store".into());
            }
            return Ok(state + 1);
        }
        if matches!(op, Op::Ret) && state != 0 {
            return Err("return before closing stores".into());
        }
        Ok(state)
    }
}

// Explore exact states, so a failure always has an entry path. One
// mask per PC suffices even for the longest supported store sequence.
fn trace(
    g: &Region,
    graph: &[Point],
    mut step: impl FnMut(usize, u8) -> Result<u8>,
) -> Result<Vec<u32>> {
    let mut masks = vec![0u32; graph.len()];
    let mut nodes = vec![(0, 0u8, None::<usize>)];
    masks[0] = 1;
    let mut i = 0;
    while i < nodes.len() {
        let (pc, state, _) = nodes[i];
        let next = step(pc, state).map_err(|e| {
            let mut path = vec![];
            let mut at = Some(i);
            while let Some(j) = at {
                path.push(g.code[nodes[j].0].line);
                at = nodes[j].2;
            }
            path.reverse();
            let start = path.len().saturating_sub(16);
            format!(
                "{e} on line {}. Path ends at lines {:?}",
                g.code[pc].line,
                &path[start..]
            )
        })?;
        for &(_, to) in &graph[pc].edges {
            let slot = masks
                .get_mut(to)
                .ok_or("event assertion has an invalid control edge")?;
            if *slot & (1 << next) == 0 {
                *slot |= 1 << next;
                nodes.push((to, next, Some(i)));
            }
        }
        i += 1;
    }
    Ok(masks)
}

#[derive(Default)]
pub(in crate::region) struct Events {
    accesses: Vec<Observation>,
    stores: Option<Stores>,
    masks: Vec<Vec<u32>>,
    tree: Vec<(usize, usize)>,
}

pub(super) fn check(
    g: &Region,
    graph: &[Point],
    labels: &Labels,
    requests: &[(usize, &str)],
) -> Result<Events> {
    let mut events = Events::default();
    if requests.is_empty() {
        return Ok(events);
    }
    let mut visited = vec![false; graph.len()];
    visited[0] = true;
    let mut todo = vec![0];
    while let Some(pc) = todo.pop() {
        for &(_, to) in &graph[pc].edges {
            let seen = visited
                .get_mut(to)
                .ok_or("event assertion has an invalid control edge")?;
            if !*seen {
                events.tree.push((pc, to));
                todo.push(to);
                *seen = true;
            }
        }
    }
    if let Some(pc) = visited.iter().position(|&b| !b) {
        return Err(format!(
            "unreachable instruction on line {}",
            g.code[pc].line
        ));
    }
    let mut stores = None;
    for &(line, s) in requests {
        if let Some(list) = s.strip_prefix("stores ") {
            if stores.replace((line, list)).is_some() {
                return Err(format!("line {line}: duplicate stores"));
            }
            continue;
        }
        if events.accesses.len() >= 16 {
            return Err("at most 16 access assertions per region".into());
        }
        let r = resolve(g, graph, labels, s, &events.accesses)
            .map_err(|e| format!("line {line}: {e}"))?;
        let masks = trace(g, graph, |pc, state| {
            if pc == r.site && state & SNAPSHOT == 0 {
                return Err(if r.write {
                    "write bypassed its marker".into()
                } else {
                    "read lacks its snapshot (marker bypassed or intervening store)".into()
                });
            }
            if pc == r.site && state & ADDRESS == 0 {
                return Err("access lacks a fresh address or index definition".into());
            }
            Ok(r.step(g, graph, pc, state))
        })
        .map_err(|e| format!("line {line}: {e}"))?;
        events.accesses.push(r);
        events.masks.push(masks);
    }
    if let Some((line, s)) = stores {
        let claim = Stores::parse(g, graph, labels, s).map_err(|e| format!("line {line}: {e}"))?;
        for &pc in &claim.sites {
            if !events
                .accesses
                .iter()
                .any(|r| r.write && r.site == pc && r.mark == claim.start)
            {
                return Err(format!(
                    "line {line}: need write assertion from the same marker for store on line {}",
                    g.code[pc].line
                ));
            }
        }
        let masks = trace(g, graph, |pc, state| claim.step(pc, g.code[pc].op, state))
            .map_err(|e| format!("line {line}: {e}"))?;
        events.stores = Some(claim);
        events.masks.push(masks);
    }
    Ok(events)
}

impl Events {
    pub(in crate::region) fn requested(&self) -> bool {
        !self.accesses.is_empty() || self.stores.is_some()
    }

    fn requests(&self) -> String {
        let mut proof = String::from("[\n");
        for a in &self.accesses {
            let lane = a.lane.map_or("none".into(), |p| format!("some {p:?}"));
            writeln!(
                proof,
                "  .access ⟨{},{},{},{},{},{},{},{},{},{},{}⟩,",
                a.write,
                a.mark,
                a.via,
                a.site,
                a.root,
                a.index,
                a.shift,
                a.address,
                a.offset,
                a.bytes,
                lane
            )
            .unwrap();
        }
        if let Some(s) = &self.stores {
            let abort = s.abort.map_or("none".into(), |pc| format!("some {pc}"));
            writeln!(
                proof,
                "  .stores ⟨{},{},{abort},{:?}⟩,",
                s.start, s.finish, s.sites
            )
            .unwrap();
        }
        proof.push(']');
        proof
    }

    // Only the proposed tables and tree can vary for given requests.
    pub(in crate::region) fn emit(&self, proof: &mut String) {
        writeln!(proof, "def entryTree : List (Nat × Nat) := {:?}", self.tree).unwrap();
        writeln!(
            proof,
            "def requestedEvents : List EventRequest := {}",
            self.requests()
        )
        .unwrap();
        proof.push_str("def eventStates : List (List (List Nat)) := [\n");
        for masks in &self.masks {
            let states: Vec<Vec<_>> = masks
                .iter()
                .map(|mask| (0..32).filter(|bit| mask & (1 << bit) != 0).collect())
                .collect();
            writeln!(proof, "  {states:?},").unwrap();
        }
        proof.push_str(
            "]\ndef checkEvent := eventAt image views graph requestedEvents eventStates\n",
        );
        let mut evidence = "rfl".to_string();
        for i in 0..self.masks.len() {
            writeln!(
                proof,
                "theorem event{i} : checkEvent {i} := by decide +kernel"
            )
            .unwrap();
            evidence = format!("(addEvent event{i} {evidence})");
        }
        writeln!(proof, "theorem eventHeader : requestSet requestedEvents && spansCode graph [0] entryTree && eventStates.length == requestedEvents.length := by decide +kernel\ntheorem eventEvidence : eventsOK image views graph requestedEvents eventStates entryTree := Bool.and_eq_true_iff.mpr ⟨eventHeader,{evidence}⟩").unwrap();
    }
}

// @ref LLP 0047.010.001#binding-the-destination — derive the
// conclusion at the caller boundary from the resolved source header,
// independently of the witness, tables and their lengths.
impl Region<'_> {
    pub fn event_contract(&self) -> Option<crate::region::EventContract> {
        if !self.events.requested() {
            return None;
        }
        let mut contract = crate::region::EventContract::default();
        for (pc, instruction) in self.code.iter().enumerate() {
            if let Op::Memory(m) = instruction.op {
                if !self.events.accesses.iter().any(|r| r.site == pc) {
                    contract.unclaimed.push(pc);
                } else if m.load {
                    contract.reads.push(pc);
                } else {
                    contract.writes.push(pc);
                }
            }
        }
        if let Some(order) = &self.events.stores {
            contract.order.clone_from(&order.sites);
        }
        let projection = if self.rows.is_empty() {
            "checked.2"
        } else {
            "checked.1.2"
        };
        let expected = self.events.requests();
        contract.conclusion = format!(
            "\nnamespace Laser.RegionCredits\nexample : EventHistories image views graph {expected} := {projection}\nend Laser.RegionCredits\n"
        );
        Some(contract)
    }
}
