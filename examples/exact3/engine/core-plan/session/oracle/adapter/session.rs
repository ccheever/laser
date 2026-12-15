// The Session still exposes the clock to Rust's unported graph. The
// corresponding Rust fields cache the K result after each publication.
use super::SlotId;
use alloc::rc::Rc;
use core::cell::RefCell;

#[allow(unused_imports, dead_code)]
pub(super) mod native {
    include!(concat!(env!("OUT_DIR"), "/session.rs"));
}

#[derive(Clone)]
pub(super) struct Port(Rc<RefCell<native::host::Session>>);

impl Port {
    pub(super) fn new() -> Self {
        let mut host = native::host::Session::new(1).unwrap();
        host.create(0).unwrap();
        Self(Rc::new(RefCell::new(host)))
    }
    pub(super) fn call(&self, op: u32, msg: &mut [u64; 10]) -> u32 {
        self.0.borrow_mut().send(0, op, &[], &[], msg).unwrap()
    }
    pub(super) fn launch(&self, now: f64, column: bool, needs: bool, selection: u32) -> bool {
        let mut msg = [0; 10];
        msg[..4].copy_from_slice(&[now.to_bits(), column as u64, needs as u64, selection as u64]);
        assert_eq!(self.call(0, &mut msg), 0);
        msg[1] != 0
    }
    pub(super) fn time(&self) -> f64 {
        let mut msg = [0; 10];
        assert_eq!(self.call(1, &mut msg), 0);
        f64::from_bits(msg[0])
    }
    pub(super) fn anchor(&self, op: u32, parent: SlotId, child: u32) -> Option<u32> {
        let mut msg = [0; 10];
        msg[0] = (parent.generation as u64) << 32 | parent.slot as u64;
        msg[1] = child as u64;
        assert_eq!(self.call(op, &mut msg), 0);
        (msg[0] != 0).then_some(msg[1] as u32)
    }
}

// The state cache provides Rust's borrowed &[String]. Only CpSession
// decides membership, order, duplicate handling and the close result.
impl Port {
    pub(super) fn modal(&self, id: &str, show: bool, cache: &mut Vec<String>) -> bool {
        let mut msg = [0; 10];
        let op = if show { 6 } else { 7 };
        let code = self
            .0
            .borrow_mut()
            .send(0, op, id.as_bytes(), &[], &mut msg)
            .unwrap();
        assert_eq!(code, 0);
        let found = msg[0] != 0;
        let mut rows = Vec::new();
        loop {
            let mut words = Vec::new();
            loop {
                msg = [0; 10];
                msg[0] = rows.len() as u64;
                msg[1] = words.len() as u64;
                assert_eq!(self.call(8, &mut msg), 0);
                let width = msg[1] as usize;
                if width == 0 {
                    assert_eq!(rows.len() as u64, msg[0]);
                    *cache = rows;
                    return found;
                }
                let take = (width - words.len()).min(8);
                words.extend_from_slice(&msg[2..2 + take]);
                if words.len() == width {
                    break;
                }
            }
            let size = (words[0] >> 32) as usize;
            let mut bytes: Vec<u8> = words[1..].iter().flat_map(|w| w.to_le_bytes()).collect();
            bytes.truncate(size);
            rows.push(String::from_utf8(bytes).unwrap());
        }
    }
}

// The graph remains the owner of publication. Offer the K writer a
// synchronous snapshot of root and parameter scalars. Other entries carry tag 2.
#[cfg(not(exact_core_no_std))]
pub(super) fn scalar_action(
    plan: &super::Plan,
    state: &super::State,
    id: super::ActionsId,
    params: &[super::Value],
    writes: &mut Vec<(super::SlotsId, super::Value)>,
) -> bool {
    use super::{SlotsId, Value};
    let action = &plan.actions[id.0 as usize];
    fn project(value: &Value) -> (u8,u64) {
        match value {
            Value::Number(n) => (0,n.to_bits()),
            Value::Bool(v) => (1,u64::from(*v)),
            _ => (2,0),
        }
    }
    let mut tags = [0u8;768];
    let mut initial = [0u64; 256];
    let mut args = [0u64; 512];
    let n = plan.slots.len();
    if n == 0 || n > initial.len() || params.len() + action.writes.len as usize > args.len() {
        return false;
    }
    for (i, bits) in initial[..n].iter_mut().enumerate() {
        let slot = &state.graph.slots[i];
        (tags[i], *bits) = if slot.cell.is_none() { (2,0) } else { project(&slot.value) };
    }
    if !state.pending_direct_slots.is_empty() {
        let port = state.session_port.as_ref().unwrap();
        if !port.overrides(state, n, true, |i, value| {
            if state.graph.slots[i].cell.is_none() { return false; }
            (tags[i], initial[i]) = project(value);
            true
        }) { return false; }
    }
    for (i, value) in params.iter().enumerate() {
        (tags[n+i], args[i]) = project(value);
    }
    let mut used = params.len();
    for i in action.writes.iter() {
        args[used] = plan.write(i).slot.0.into();
        used += 1;
    }
    let mut msg = [
        id.0.into(),
        plan.actions.len() as u64,
        action.params.len.into(),
        params.len() as u64,
    ];
    let mut stores = [0u64; 768];
    let tags = &tags[..n+params.len()];
    let mixed = tags.iter().any(|&tag| tag != 0);
    let status = if mixed {
        native::ffi::cp_session_scalars(plan.code(action.body), tags, &initial[..n],
                                       &args[..used], &mut msg, &mut stores)
    } else {
        native::ffi::cp_session_intents(plan.code(action.body), &initial[..n],
                                       &args[..used], &mut msg, &mut stores)
    }.unwrap();
    if status != 0 {
        return false;
    }
    let port = state.session_port.as_ref().unwrap();
    for row in stores[..msg[0] as usize * 3].chunks_exact(3) {
        let slot = SlotsId(row[0] as u32);
        let value = match row[0] >> 32 {
            0 => Value::Number(f64::from_bits(row[1])),
            1 => Value::Bool(row[1] != 0),
            t => panic!("scalar tag {t}"),
        };
        writes.push((slot, value));
        port.store_pc(slot, row[2] as u32);
    }
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        if mixed {
            std::eprintln!("K scalar {} stores {:?}", id.0, &stores[..msg[0] as usize * 3]);
        } else {
            std::eprintln!("K action {} stores {}", id.0, msg[0]);
        }
    }
    true
}

// Only K decides which source
// indices survive each commit.
// Port owns the committed byte frames. Keep a projection only while
// Rust callers can borrow the &[String] returned by journal().
pub(super) struct Journal {
    port: Port,
    view: core::cell::OnceCell<Vec<String>>,
}

impl Journal {
    pub(super) fn new(port: Port) -> Self {
        Self {
            port,
            view: core::cell::OnceCell::new(),
        }
    }

    fn reserve_lengths(&self, lengths: &[u64]) -> Result<(), super::CoreFault> {
        if lengths.is_empty() {
            return Ok(());
        }
        match self
            .port
            .0
            .borrow_mut()
            .send(0, 49, &[], lengths, &mut [0; 10])
            .unwrap()
        {
            0 => Ok(()),
            6 => Err(super::CoreFault::AllocationRefused),
            code => panic!("journal reserve status {code}"),
        }
    }

    // A caller knowing only the number of lines can reserve their
    // headers. Settlement knows the byte lengths and reserves both.
    #[cfg(test)]
    pub(super) fn reserve(&mut self, n: usize) {
        self.reserve_lengths(&vec![0; n]).unwrap();
    }

    pub(super) fn push(&mut self, line: String) {
        let status = self
            .port
            .0
            .borrow_mut()
            .send(0, 9, line.as_bytes(), &[], &mut [0; 10])
            .unwrap();
        assert_eq!(status, 0);
        self.view.take();
    }

    pub(super) fn extend(&mut self, lines: Vec<String>) {
        for line in lines {
            self.push(line);
        }
    }

    pub(super) fn lines(&self) -> &[String] {
        self.view.get_or_init(|| {
            let mut host = self.port.0.borrow_mut();
            let mut width = [0];
            assert_eq!(host.send(0, 50, &[], &[], &mut width).unwrap(), 0);
            let mut packed = vec![0; width[0] as usize + 1];
            assert_eq!(host.send(0, 50, &[], &[], &mut packed).unwrap(), 0);
            assert_eq!(packed[0], width[0]);
            let mut lines = Vec::new();
            let mut cursor = 1;
            while cursor < packed.len() {
                let header = packed[cursor];
                assert_eq!(header as u32, 0);
                cursor += 1;
                let len = (header >> 32) as usize;
                let end = cursor + len.div_ceil(8);
                let mut bytes = Vec::with_capacity((end - cursor) * 8);
                for word in &packed[cursor..end] {
                    bytes.extend_from_slice(&word.to_le_bytes());
                }
                bytes.truncate(len);
                lines.push(String::from_utf8(bytes).unwrap());
                cursor = end;
            }
            if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                std::eprintln!("K journal view {} words {}", lines.len(), width[0]);
            }
            lines
        })
    }

    pub(super) fn prepare(&self, mut lines: Vec<String>) -> Result<Vec<String>, super::CoreFault> {
        use super::CoreFault::AllocationRefused;
        let mut text = Vec::new();
        let mut ends = Vec::new();
        let mut ids = Vec::new();
        ends.try_reserve_exact(lines.len())
            .map_err(|_| AllocationRefused)?;
        ids.try_reserve_exact(lines.len())
            .map_err(|_| AllocationRefused)?;
        ids.resize(lines.len(), 0);
        for line in &lines {
            text.try_reserve(line.len())
                .map_err(|_| AllocationRefused)?;
            text.extend_from_slice(line.as_bytes());
            ends.push(text.len() as u64);
        }
        let answer =
            native::ffi::cp_session_once(&text, &ends, &mut ids).map_err(|_| AllocationRefused)?;
        match answer >> 32 {
            0 => (),
            6 => return Err(AllocationRefused),
            code => panic!("journal status {code}"),
        }
        let count = answer as usize;
        #[cfg(not(exact_core_no_std))]
        if !lines.is_empty() && std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K journal {} lines {}", lines.len(), count);
        }
        for (dst, &src) in ids[..count].iter().enumerate() {
            lines.swap(dst, src as usize);
            ends[dst] = lines[dst].len() as u64;
        }
        self.reserve_lengths(&ends[..count])?;
        lines.truncate(count);
        Ok(lines)
    }
}

#[cfg(not(exact_core_no_std))]
impl Port {
    pub(super) fn set_frames(&self, frames: super::BTreeMap<String, [f64; 4]>) {
        let mut keys = String::new();
        let mut data = Vec::new();
        for (key, coords) in frames {
            keys.push_str(&key);
            data.push(keys.len() as u64);
            data.extend(coords.map(f64::to_bits));
        }
        let status = self
            .0
            .borrow_mut()
            .send(0, 27, keys.as_bytes(), &data, &mut [0; 10])
            .unwrap();
        assert_eq!(status, 0);
    }

    pub(super) fn geometry(
        &self,
        op: exact_plan::Stdlib,
        args: &[super::Value],
        pc: usize,
    ) -> Result<super::Value, super::Trap> {
        use super::{Opcode, Trap, Value};
        let key = args.first().and_then(Value::as_str);
        let mut msg = [0; 10];
        msg[0] = match op {
            exact_plan::Stdlib::Frame => 0,
            exact_plan::Stdlib::Measure => 1,
            _ => 2,
        };
        msg[1] = key.is_some() as u64;
        let status = self
            .0
            .borrow_mut()
            .send(0, 28, key.unwrap_or_default().as_bytes(), &[], &mut msg)
            .unwrap();
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K geometry {status} missing {}", msg[5]);
        }
        match status {
            0 => Ok(Value::record(vec![
                Value::Number(f64::from_bits(msg[0])),
                Value::Number(f64::from_bits(msg[1])),
                Value::Number(f64::from_bits(msg[2])),
                Value::Number(f64::from_bits(msg[3])),
                Value::Bool(msg[4] != 0),
                Value::Bool(msg[5] != 0),
            ])),
            15 => Err(Trap::TypeMismatch {
                pc,
                op: Opcode::Call,
            }),
            16 => Err(Trap::MissingCapability {
                pc,
                capability: "geometry",
            }),
            code => panic!("geometry status {code}"),
        }
    }
}

// The Rust slice is a cache for the public borrowed view. CpSession
// holds the queue and reports the order of the argument loans.
type Command = (String, Vec<super::Value>);

impl Port {
    pub(super) fn enqueue(&self, rows: &[Command], append: bool) {
        let mut names = String::new();
        let mut batch = Vec::new();
        for (key, values) in rows {
            names.push_str(key);
            batch.push((key.len() as u64) << 32 | values.len() as u64);
            batch.extend(0..values.len() as u64);
        }
        let mut msg = [0; 10];
        msg[0] = append.into();
        let code = self
            .0
            .borrow_mut()
            .send(0, 47, names.as_bytes(), &batch, &mut msg)
            .unwrap();
        assert_eq!(code, 0);
    }

    pub(super) fn drain(
        &self,
        commands: &mut Vec<Command>,
        mode: u64,
        key: &str,
        answers: &[u64],
    ) -> Vec<Command> {
        let mut order = vec![0; commands.len() + 1];
        order[0] = mode;
        let code = self
            .0
            .borrow_mut()
            .send(0, 48, key.as_bytes(), answers, &mut order)
            .unwrap();
        assert_eq!(code, 0);
        let count = order[0] as usize;
        #[cfg(not(exact_core_no_std))]
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            if mode == 2 {
                std::eprintln!("K drain {} selected {count}", commands.len());
            } else {
                std::eprintln!("K queue {mode} {} selected {count}", commands.len());
            }
        }
        let mut source = core::mem::take(commands);
        let mut project = |indices: &[u64]| {
            indices
                .iter()
                .map(|&i| core::mem::take(&mut source[i as usize]))
                .collect::<Vec<_>>()
        };
        let (selected, kept) = order[1..].split_at(count);
        *commands = project(kept);
        project(selected)
    }
}

// The graph owns each borrowed Value. K decides its position and
// lifetime in the pending table. The slot id serves as its opaque key.
#[cfg(not(exact_core_no_std))]
impl Port {
    pub(super) fn set_direct(&self, slot: super::SlotsId, value: &super::Value) -> usize {
        use super::Value;
        let (kind, bits) = match value {
            Value::Number(x) => (1, x.to_bits()),
            Value::Bool(v) => (2, u64::from(*v)),
            Value::Unit => (3, 0),
            Value::Option(None) => (4, 0),
            _ => (0, 0),
        };
        let mut msg = [0; 10];
        msg[..3].copy_from_slice(&[slot.0.into(), bits, kind]);
        assert_eq!(self.call(116, &mut msg), 0);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K direct {} at {}", slot.0, msg[0]);
        }
        msg[0] as usize
    }

    // Only the arbitrary value loans use the borrowed view here. K
    // returns primitives with their exact bits, including signed zero.
    pub(super) fn prepend_direct(
        &self, view: &[super::Value], writes: &mut Vec<(super::SlotsId, super::Value)>,
    ) {
        use super::{SlotsId, Value};
        if view.is_empty() { return; }
        let mut words = vec![0; 1 + view.len()*2];
        assert_eq!(self.0.borrow_mut().send(0, 117, &[], &[], &mut words).unwrap(), 0);
        assert_eq!(words[0], view.len() as u64);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K prefix {words:?}");
        }
        let mut merged = Vec::with_capacity(view.len() + writes.len());
        for (i, row) in words[1..].chunks_exact(2).enumerate() {
            let v = match row[0]>>32 {
                0 => view[i].clone(),
                1 => Value::Number(f64::from_bits(row[1])),
                2 => Value::Bool(row[1] != 0),
                3 => Value::Unit,
                4 => Value::Option(None),
                _ => unreachable!(),
            };
            merged.push((SlotsId(row[0] as u32), v));
        }
        merged.append(writes);
        *writes = merged;
    }

    pub(super) fn direct<'a>(
        &self,
        id: super::SlotsId,
        values: &'a [super::Value],
    ) -> Option<&'a super::Value> {
        let mut msg = [0; 10];
        msg[0] = id.0.into();
        assert_eq!(self.call(31, &mut msg), 0);
        if msg[0] == 0 {
            return None;
        }
        Some(&values[msg[2] as usize])
    }
}

#[cfg(not(exact_core_no_std))]
impl Port {
    pub(super) fn named<'a>(
        &self,
        query: &str,
        rows: impl Iterator<Item = (&'a str, bool)>,
    ) -> Option<u32> {
        let mut bytes = String::from(query);
        let mut ends = Vec::new();
        for (name, scoped) in rows {
            bytes.push_str(name);
            let end = u32::try_from(bytes.len()).expect("plan name offset");
            ends.push(u64::from(end) | (u64::from(scoped) << 32));
        }
        let mut msg = [0; 10];
        msg[0] = query.len() as u64;
        let status = self
            .0
            .borrow_mut()
            .send(0, 33, bytes.as_bytes(), &ends, &mut msg)
            .unwrap();
        assert_eq!(status, 0);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K name {} result {}", ends.len(), msg[0]);
        }
        (msg[0] != u64::from(u32::MAX)).then_some(msg[0] as u32)
    }
}

#[cfg(not(exact_core_no_std))]
pub(super) fn armed(timers: &[super::timers::TimerSlot]) -> Vec<(usize, f64)> {
    let mut rows = Vec::with_capacity(timers.len() * 2);
    for slot in timers {
        rows.extend([u64::from(slot.armed), slot.next_ms.to_bits()]);
    }
    let mut out = vec![0; rows.len() + 1];
    let status = native::ffi::cp_session_armed(true, &rows, &mut out).unwrap();
    assert_eq!(status, 0);
    let total = out[0] as usize;
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K timers {} armed {total}", timers.len());
    }
    out[1..1 + total * 2]
        .chunks_exact(2)
        .map(|pair| (pair[0] as usize, f64::from_bits(pair[1])))
        .collect()
}

impl Port {
    pub(super) fn set_change(&self, key: Option<f64>) {
        let mut msg = [0; 10];
        msg[0] = u64::from(key.is_some());
        msg[1] = key.unwrap_or_default().to_bits();
        assert_eq!(self.call(36, &mut msg), 0);
    }

    pub(super) fn change(&self) -> Option<f64> {
        let mut msg = [0; 10];
        assert_eq!(self.call(37, &mut msg), 0);
        (msg[0] != 0).then(|| f64::from_bits(msg[1]))
    }
}

#[cfg(not(exact_core_no_std))]
impl Port {
    pub(super) fn begin_action(&self, id: u32) {
        let mut msg = [0; 10];
        msg[0]=id.into();
        assert_eq!(self.call(113,&mut msg),0);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K active 113 {id} 0 0 0");
        }
    }

    pub(super) fn store_pc(&self, slot: super::SlotsId, pc: u32) {
        let mut msg = [0; 10];
        msg[..2].copy_from_slice(&[slot.0.into(), pc.into()]);
        assert_eq!(self.call(114, &mut msg), 0);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K active 114 {} {pc} {} {}",slot.0,msg[0],msg[1]);
        }
    }

    pub(super) fn end_action(&self) {
        assert_eq!(self.call(115,&mut [0;10]),0);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K active 115 0 0 0 0");
        }
    }

    pub(super) fn last_pc(&self, slot: super::SlotsId) -> Option<u64> {
        let mut msg = [0; 10];
        msg[0] = slot.0.into();
        assert_eq!(self.call(40, &mut msg), 0);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K write site {} present {}", slot.0, msg[0]);
        }
        (msg[0] != 0).then_some(msg[1])
    }

    pub(super) fn clear_pcs(&self) {
        assert_eq!(self.call(41, &mut [0; 10]), 0);
    }
}

impl Port {
    pub(super) fn set_effect(&self, op: u32, yes: bool) {
        let mut msg = [0; 10];
        msg[0] = yes.into();
        assert_eq!(self.call(op, &mut msg), 0);
    }

    pub(super) fn take_reset(&self) -> bool {
        let mut msg = [0; 10];
        assert_eq!(self.call(46, &mut msg), 0);
        msg[0] != 0
    }

    pub(super) fn disjoint(&self, prior: u64, next: &exact_core_eval::routes::Router) -> bool {
        let mut msg = [0; 10];
        msg[1] = prior;
        msg[2] = next.next;
        let ids: Vec<_> = next
            .tabs
            .iter()
            .flat_map(|t| t.stack.iter().map(|e| e.id))
            .collect();
        let code = self
            .0
            .borrow_mut()
            .send(0, 44, &[], &ids, &mut msg)
            .unwrap();
        assert_eq!(code, 0);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K reset {prior} {} {}", next.next, msg[0]);
        }
        msg[0] != 0
    }

    pub(super) fn dialog(&self, name: &str, arity: usize, target: impl FnOnce() -> bool) -> bool {
        let ask = |answer| {
            let mut msg = [0; 10];
            msg[0] = arity as u64;
            msg[1] = answer;
            let code = self
                .0
                .borrow_mut()
                .send(0, 43, name.as_bytes(), &[], &mut msg)
                .unwrap();
            assert!(code == 0 || code == 17);
            (code, msg[0])
        };
        match ask(0) {
            (0, 0) => true,
            (0, 1) => {
                let (code, pending) = ask(1 + u64::from(target()));
                if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                    std::eprintln!("K dialog {name} {code}");
                }
                (code, pending) == (0, 0)
            }
            _ => false,
        }
    }
}

#[cfg(not(exact_core_no_std))]
impl Port {
    pub(super) fn resource_visible<'a>(
        &self,
        pending: bool,
        failed: bool,
        value: &super::Value,
        stand_in: impl FnOnce() -> &'a super::Value,
    ) -> bool {
        use super::Value;
        let decide = |kind: u64, left: u64, right: u64, text: &[u8]| {
            let mut msg = [0; 10];
            msg[..5].copy_from_slice(&[pending as u64, failed as u64, kind, left, right]);
            assert_eq!(
                self.0
                    .borrow_mut()
                    .send(0, 51, text, &[], &mut msg)
                    .unwrap(),
                0
            );
            if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                std::eprintln!("K resource {} decision {}", kind, msg[0]);
            }
            msg[0]
        };
        match decide(0, 0, 0, &[]) {
            0 => false,
            1 => true,
            2 => {
                let other = stand_in();
                if let (Value::Number(a), Value::Number(b)) = (value, other) {
                    decide(1, a.to_bits(), b.to_bits(), &[]) == 1
                } else if let (Value::Bool(a), Value::Bool(b)) = (value, other) {
                    decide(4, *a as u64, *b as u64, &[]) == 1
                } else if let (Some(a), Some(b)) = (value.as_str(), other.as_str()) {
                    let mut text = String::from(a);
                    text.push_str(b);
                    decide(2, a.len() as u64, 0, text.as_bytes()) == 1
                } else {
                    let answer = native::ffi::cp_session_other(
                        &mut value.to_bytes(), &mut other.to_bytes(),
                    ).unwrap();
                    assert!(answer <= 1);
                    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                        std::eprintln!("K resource 3 decision {answer}");
                    }
                    answer == 1
                }
            }
            code => panic!("resource decision {code}"),
        }
    }
}

impl Port {
    pub(super) fn failure_target(
        &self,
        head: bool,
        linked: bool,
        pages: bool,
        more: bool,
        snapshot: bool,
    ) -> u64 {
        let mut msg = [0; 10];
        msg[..5].copy_from_slice(&[head, linked, pages, more, snapshot].map(u64::from));
        assert_eq!(self.call(52, &mut msg), 0);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!(
                "K failure {},{},{},{},{} target {}",
                head as u64,
                linked as u64,
                pages as u64,
                more as u64,
                snapshot as u64,
                msg[0]
            );
        }
        msg[0]
    }
}

impl Port {
    pub(super) fn reschedule(
        &self,
        plan: &super::Plan,
        timers: &mut [super::timers::TimerSlot],
        has_book: bool,
        due: crate::Due,
        nominal: f64,
        done: f64,
        cutoff: f64,
    ) -> bool {
        let mut msg = [0; 10];
        match due {
            crate::Due::Timer(i) => {
                msg[0] = 1;
                msg[1] = i as u64;
                msg[2] = timers.len() as u64;
                if let Some(slot) = timers.get(i) {
                    let row = &plan.timers[i];
                    msg[3] = super::timers::flags(row) as u64 | (row.interval_ms as u64) << 32;
                    msg[4] = slot.armed as u64;
                    msg[5] = slot.words[6];
                    msg[6] = slot.next_ms.to_bits();
                }
            }
            crate::Due::Poll(i) => {
                msg[0] = 2;
                msg[1] = i as u64;
                msg[2] = has_book as u64;
            }
            _ => {}
        }
        msg[7..].copy_from_slice(&[nominal, done, cutoff].map(f64::to_bits));
        let index = msg[1] as usize;
        assert_eq!(self.call(53, &mut msg), 0);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K reschedule {} deadline {}", msg[0], msg[1]);
        }
        match msg[0] {
            0 => false,
            1 => {
                timers[index].words[3] = msg[1];
                timers[index].project();
                false
            }
            2 => true,
            code => panic!("reschedule result {code}"),
        }
    }
}

impl Port {
    pub(super) fn site(
        &self,
        mode: u64,
        occurrence: Option<u32>,
        fixed: Option<exact_plan::NodesId>,
        declaration: Option<u32>,
    ) -> u64 {
        let encode = |i: u32| i as u64 + 1;
        let mut msg = [0; 10];
        msg[..4].copy_from_slice(&[
            mode,
            occurrence.map_or(0, encode),
            fixed.map_or(0, |id| encode(id.0)),
            declaration.map_or(0, encode),
        ]);
        assert_eq!(self.call(54, &mut msg), 0);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K site {mode} result {}", msg[0]);
        }
        msg[0]
    }

    pub(super) fn role<'a>(
        &self,
        fixed: Option<(bool, Option<&'a str>)>,
        repeated: Option<(bool, Option<&'a str>)>,
        live: bool,
    ) -> Option<(bool, Option<&'a str>)> {
        let mut msg = [0; 10];
        msg[0] = fixed.map_or(0, |(shown, _)| shown as u64 + 1);
        msg[1] = repeated.map_or(0, |(shown, _)| shown as u64 + 1);
        msg[2] = live as u64;
        assert_eq!(self.call(55, &mut msg), 0);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K role {} shown {}", msg[0], msg[1]);
        }
        let name = match msg[0] {
            0 => return None,
            1 => fixed.unwrap().1,
            2 => repeated.unwrap().1,
            3 => None,
            code => panic!("role source {code}"),
        };
        Some((msg[1] != 0, name))
    }

    pub(super) fn handler(
        &self,
        plan: &super::Plan,
        chosen: u64,
        kind: exact_plan::EventKind,
    ) -> Option<exact_plan::HandlersRow> {
        let range = chosen
            .checked_sub(1)
            .and_then(|i| plan.nodes.get(i as usize))
            .map(|r| r.handlers)
            .unwrap_or_default();
        let events: Vec<_> = range.iter().map(|i| plan.handler(i).event as u8).collect();
        let mut msg = [0; 10];
        msg[..4].copy_from_slice(&[
            chosen,
            plan.nodes.len() as u64,
            range.start as u64,
            kind as u64,
        ]);
        assert_eq!(
            self.0
                .borrow_mut()
                .send(0, 56, &events, &[], &mut msg)
                .unwrap(),
            0
        );
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K handler {} result {}", kind as u64, msg[0]);
        }
        msg[0]
            .checked_sub(1)
            .map(|i| plan.handler(exact_plan::HandlersId(i as u32)).clone())
    }
}

impl Port {
    pub(super) fn payload(
        &self,
        mode: u64,
        kind: exact_plan::EventKind,
        bound: usize,
        declared: u32,
        offered: usize,
    ) -> usize {
        let mut msg = [0; 10];
        msg[..5].copy_from_slice(&[
            mode,
            kind as u64,
            bound as u64,
            declared as u64,
            offered as u64,
        ]);
        assert_eq!(self.call(57, &mut msg), 0);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K payload {mode} kind {} count {}", kind as u64, msg[0]);
        }
        msg[0] as usize
    }
}

impl Port {
    pub(super) fn canonical(
        &self,
        plan: &super::Plan,
        state: Option<&super::State>,
        options: super::hooks::CanonicalPlanOptions,
        out: &mut Vec<u8>,
        opaque: &mut Vec<&'static str>,
        work_items: &mut usize,
    ) {
        let mut bytes = Vec::new();
        let mut ends = Vec::new();
        if let Some(state) = state {
            for i in 0..plan.slots.len() {
                if plan.router != Some(exact_plan::SlotsId(i as u32)) {
                    bytes.extend_from_slice(&state.graph.slots[i].value.to_bytes());
                }
                ends.push(bytes.len() as u64);
            }
        }
        let max_bytes = 29 + ends.len() * 12 + bytes.len();
        let mut msg = vec![0; 3 + max_bytes.div_ceil(8)];
        msg[1] = state.map_or(0, |s| s.settled_ms.to_bits());
        msg[2] = options.force_opaque_seed as u64
            | (options.omit_first_slot_seed as u64) << 1
            | (options.quadratic_rescan_seed as u64) << 2;
        msg[3] = state.and(plan.router).map_or(0, |id| id.0 as u64 + 1);
        assert_eq!(
            self.0
                .borrow_mut()
                .send(0, 58, &bytes, &ends, &mut msg)
                .unwrap(),
            0
        );
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K canonical {} {} {}", msg[0], msg[1], msg[2]);
        }
        let size = usize::try_from(msg[0]).unwrap();
        assert!(size <= max_bytes);
        if msg[2] != 0 {
            opaque.push("Core.seed_opaque");
        }
        *work_items += usize::try_from(msg[1]).unwrap();
        out.extend(msg[3..].iter().flat_map(|w| w.to_le_bytes()).take(size));
    }
}

impl Port {
    pub(super) fn canonical_tail(&self, timers: &[super::timers::TimerSlot], out: &mut Vec<u8>) {
        let mut rows = Vec::with_capacity(timers.len() * 2);
        for slot in timers {
            rows.extend([u64::from(slot.armed), slot.next_ms.to_bits()]);
        }
        let mut msg = vec![0; 3 + (16 + 9 * timers.len()).div_ceil(8)];
        let mut host = self.0.borrow_mut();
        assert_eq!(host.send(0, 59, &[], &rows, &mut msg).unwrap(), 0);
        let size = usize::try_from(msg[0]).unwrap();
        if size > (msg.len() - 3) * 8 {
            msg.resize(3 + size.div_ceil(8), 0);
            msg[0] = 0;
            assert_eq!(host.send(0, 59, &[], &rows, &mut msg).unwrap(), 0);
            assert_eq!(msg[0], size as u64);
        }
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K modal-timer bytes {size}");
        }
        out.extend(msg[3..].iter().flat_map(|w| w.to_le_bytes()).take(size));
    }
}

impl Port {
    pub(super) fn canonical_routes(
        &self,
        router: Option<exact_core_eval::routes::Router>,
        raw: bool,
        out: &mut Vec<u8>,
    ) -> alloc::collections::BTreeMap<u64, u64> {
        let mut text = Vec::new();
        let mut facts = Vec::new();
        if let Some(router) = router {
            facts.extend([router.next, router.tab.len() as u64, router.tabs.len() as u64]);
            text.extend_from_slice(router.tab.as_bytes());
            for tab in router.tabs {
                facts.extend([tab.name.len() as u64, tab.stack.len() as u64]);
                text.extend_from_slice(tab.name.as_bytes());
                for entry in tab.stack {
                    facts.extend([entry.id, entry.url.len() as u64, entry.fragment.len() as u64]);
                    text.extend_from_slice(entry.url.as_bytes());
                    text.extend_from_slice(entry.fragment.as_bytes());
                }
            }
        }
        let max_bytes = 1 + facts.len() * 8 + text.len();
        let mut msg = vec![0; 3 + max_bytes.div_ceil(8)];
        let mut host = self.0.borrow_mut();
        msg[1] = raw as u64;
        assert_eq!(host.send(0, 60, &text, &facts, &mut msg).unwrap(), 0);
        let size = usize::try_from(msg[0]).unwrap();
        let count = usize::try_from(msg[1]).unwrap();
        assert!(size <= max_bytes && count <= msg.len() - 3);
        out.extend(msg[3..].iter().flat_map(|w| w.to_le_bytes()).take(size));
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K routes {size} visits {count}");
        }
        if count == 0 {
            return alloc::collections::BTreeMap::new();
        }
        msg[..3].copy_from_slice(&[0, raw as u64, 1]);
        assert_eq!(host.send(0, 60, &text, &facts, &mut msg).unwrap(), 0);
        assert_eq!(msg[1], count as u64);
        msg[3..3 + count].iter().enumerate().map(|(i, &id)| (id, i as u64)).collect()
    }
}

impl Port {
    pub(super) fn canonical_scene(
        &self,
        roots: &[SlotId],
        reader: &exact_core::scene_delta::ReaderProjection,
        site: impl Fn(SlotId) -> Option<exact_plan::NodesId>,
        out: &mut Vec<u8>,
        work: &mut usize,
    ) {
        if roots.is_empty() {
            return;
        }
        let pack = |id: SlotId| (id.generation as u64) << 32 | id.slot as u64;
        let mut ids: Vec<_> = roots.iter().copied().map(pack).collect();
        let mut msg = vec![0; 10];
        assert_eq!(self.0.borrow_mut().send(0, 61, &[], &ids, &mut msg).unwrap(), 0);
        while msg[0] & 1 != 0 {
            let bits = msg[1];
            let slot = SlotId { slot: bits as u32, generation: (bits >> 32) as u32 };
            let node = site(slot).map_or(0, |id| id.0 as u64 + 1);
            let text = reader.get(slot).and_then(|row| row.text.try_string().ok()).unwrap_or_default();
            let order = reader.child_order(slot);
            ids.clear();
            ids.extend((0..order.len()).filter_map(|i| order.get(i)).map(pack));
            msg.resize(3 + (17 + text.len()).div_ceil(8), 0);
            msg[..4].copy_from_slice(&[bits, node, 0, 0]);
            assert_eq!(self.0.borrow_mut().send(0, 62, text.as_bytes(), &ids, &mut msg).unwrap(), 0);
            *work += (msg[0] >> 1) as usize;
            let size = usize::try_from(msg[2]).unwrap();
            assert!(size <= 17 + text.len());
            if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                std::eprintln!("K scene {bits} {} {} {size}", msg[0], msg[1]);
            }
            out.extend(msg[3..].iter().flat_map(|w| w.to_le_bytes()).take(size));
        }
    }
}

impl Port {
    pub(super) fn canonical_cells(
        &self,
        plan: &super::Plan,
        state: &super::State,
        enabled: bool,
        omit: bool,
        out: &mut Vec<u8>,
        work: &mut usize,
    ) {
        use exact_core_eval::ResourcePart;
        let mut bytes = Vec::new();
        let mut facts = Vec::new();
        if let Some(data) = state.data.as_ref().filter(|_| enabled) {
            facts.extend([plan.resources.len() as u64, plan.mutations.len() as u64]);
            for i in 0..plan.resources.len() {
                facts.push(plan.pagination(exact_plan::ResourcesId(i as u32)).is_some() as u64);
                for part in [ResourcePart::Value, ResourcePart::Pending, ResourcePart::Failed, ResourcePart::Current] {
                    bytes.extend_from_slice(&state.graph.slots[data.cell(i, part)].value.to_bytes());
                    facts.push(bytes.len() as u64);
                }
            }
            for i in 0..plan.mutations.len() {
                let base = state.mutation_start + i * 2;
                for cell in [base, base + 1] {
                    bytes.extend_from_slice(&state.graph.slots[cell].value.to_bytes());
                    facts.push(bytes.len() as u64);
                }
            }
        }
        let max_bytes = 17 + bytes.len() + 8 * plan.resources.len();
        let mut msg = vec![0; 3 + max_bytes.div_ceil(8)];
        msg[1] = omit as u64;
        assert_eq!(self.0.borrow_mut().send(0, 63, &bytes, &facts, &mut msg).unwrap(), 0);
        let size = usize::try_from(msg[0]).unwrap();
        assert!(size <= max_bytes);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K data {size} work {}", msg[1]);
        }
        *work += usize::try_from(msg[1]).unwrap();
        out.extend(msg[3..].iter().flat_map(|w| w.to_le_bytes()).take(size));
    }
}

impl Port {
    pub(super) fn component_chain(&self, plan: &super::Plan, address: &str) -> Vec<u32> {
        let mut defs = vec![plan.component_uses.len() as u64];
        defs.extend(plan.component_uses.iter().map(|u| u.def.0 as u64));
        defs.extend(plan.component_slots.iter().map(|sl| sl.def.0 as u64));
        let mut msg = vec![0; 1 + address.len() / 5];
        assert_eq!(self.0.borrow_mut().send(0, 64, address.as_bytes(), &defs, &mut msg).unwrap(), 0);
        let count = usize::try_from(msg[0]).unwrap();
        let chain: Vec<_> = msg[1..1 + count].iter().map(|&id| id as u32).collect();
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K component {chain:?}");
        }
        chain
    }
}

impl Port {
    pub(super) fn preorder<'a>(
        &'a self,
        roots: &[SlotId],
        reader: &'a exact_core::scene_delta::ReaderProjection,
    ) -> impl Iterator<Item = SlotId> + 'a {
        let pack = |id: SlotId| (id.generation as u64) << 32 | id.slot as u64;
        let mut ids: Vec<_> = roots.iter().copied().map(pack).collect();
        let mut msg = [0; 10];
        assert_eq!(self.0.borrow_mut().send(0, 61, &[], &ids, &mut msg).unwrap(), 0);
        core::iter::from_fn(move || {
            if msg[0] == 0 { return None; }
            let bits = msg[1];
            let slot = SlotId { slot: bits as u32, generation: (bits >> 32) as u32 };
            let order = reader.child_order(slot);
            ids.clear();
            ids.extend((0..order.len()).filter_map(|i| order.get(i)).map(pack));
            msg[0] = bits;
            assert_eq!(self.0.borrow_mut().send(0, 69, &[], &ids, &mut msg).unwrap(), 0);
            if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                std::eprintln!("K preorder {bits} {},{},{}", msg[0], msg[1], msg[2]);
            }
            Some(slot)
        })
    }
}

include!("params.rs");
include!("number_pages.rs");

pub(super) fn check_parameters(
    p: &super::Plan,
    row: &exact_plan::ActionsRow,
    params: &[super::Value],
) -> Result<(), super::ActionError> {
    use exact_core_eval::ValueError;
    if params.is_empty() { return Ok(()); }
    let table = ParamSchema::new(p);
    let mut stack = [0; 192];
    let mut extra = Vec::new();
    for (id, arg) in row.params.iter().zip(params) {
        let param = p.param(id);
        let name = p.str(param.name);
        let status = if let Some((status, _)) = number_pages(&table, 0, name.as_bytes(), param.ty.0, arg) {
            status
        } else {
            loop {
                let frames = if extra.is_empty() { &mut stack[..] } else { &mut extra[..] };
                let n = native::ffi::cp_session_param(
                    name.as_bytes(), param.ty.0, &table.rows, &table.fields, &table.names,
                    &mut arg.to_bytes(), frames,
                ).unwrap();
                if n != u32::MAX - 7 { break n; }
                let size = frames.len() * 2;
                extra.resize(size, 0);
            }
        };
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K param {name} {} {status}", param.ty.0);
        }
        let error = match status {
            0 => continue,
            1 => ValueError::Type,
            2 => ValueError::NonFinite,
            3 => ValueError::StringTooLong,
            _ => panic!("parameter status {status}"),
        };
        return Err(super::ActionError::argument(error, p.str(row.name), name));
    }
    Ok(())
}

impl Port {
    pub(super) fn surface(&self, text: &[u8], ends: &[u64], input: [u64; 7]) -> (u64, usize) {
        let mut msg = [0; 10];
        msg[..7].copy_from_slice(&input);
        assert_eq!(self.0.borrow_mut().send(0, 71, text, ends, &mut msg).unwrap(), 0);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K surface {} {} {}", input[5], msg[0], msg[1]);
        }
        (msg[0], msg[1] as usize)
    }

    pub(super) fn surface_literal(plan: &super::Plan, code: &[u8]) -> Option<super::Value> {
        use super::Value;
        let mut dst = [0; 3];
        let status = native::ffi::cp_literal(code, &mut dst).unwrap();
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K surface literal {status} {} {}", dst[1], dst[2]);
        }
        if status != 0 { return None; }
        Some(match dst[1] {
            0 => Value::Bool(dst[2] != 0),
            1 => Value::Number(f64::from_bits(dst[2])),
            2 => Value::str(plan.str(exact_plan::StrId(dst[2] as u32))),
            _ => unreachable!(),
        })
    }
}

include!("window.rs");

impl Port {
    pub(super) fn window_rows(
        &self, plan: &super::Plan, rows: &[usize], old: u32, next: u32,
    ) -> Vec<usize> {
        let (text, ends) = window_schema(plan, rows);
        let mut cursor = 0;
        let mut result = Vec::new();
        loop {
            let mut msg = [0; 10];
            msg[..3].copy_from_slice(&[old.into(), next.into(), cursor]);
            assert_eq!(self.0.borrow_mut().send(0, 73, &text, &ends, &mut msg).unwrap(), 0);
            let page = &msg[..2+msg[1] as usize];
            if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                std::eprintln!("K window {old} {next} {cursor} {page:?}");
            }
            result.extend(page[2..].iter().map(|&j| rows[j as usize]));
            if msg[0] == 0 { return result; }
            assert!(msg[0] > cursor);
            cursor = msg[0];
        }
    }
}

impl Port {
    pub(super) fn refresh(&self, name: &str, data: bool, sources: &[&str]) -> bool {
        let mut text = name.as_bytes().to_vec();
        let ends = sources.iter().map(|s| {
            text.extend(s.as_bytes());
            text.len() as u64
        }).collect::<Vec<_>>();
        let mut msg = [0; 10];
        msg[..2].copy_from_slice(&[name.len() as u64, data as u64]);
        assert_eq!(self.0.borrow_mut().send(0, 74, &text, &ends, &mut msg).unwrap(), 0);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K refresh {name} {}", msg[0]);
        }
        msg[0] != 0
    }
}

// At most one immutable type projection per settlement. No projection
// is retained across plan replacement or allocated for an empty turn.
#[derive(Default)]
pub(super) struct TypeCheck(core::cell::OnceCell<ParamSchema>, pub(super) core::cell::Cell<u32>);

impl TypeCheck {
    pub(super) fn check(&self, p: &super::Plan, kind: u32, ty: exact_plan::TypesId, v: &super::Value) -> u32 {
        let table = self.0.get_or_init(|| ParamSchema::new(p));
        if let Some((status, visits)) = number_pages(table, kind, &[], ty.0, v) {
            if kind == 3 { self.1.set(visits); }
            if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                std::eprintln!("K candidate {kind} {} {status}", ty.0);
            }
            return status;
        }
        let mut stack = [0; 192];
        let mut extra = Vec::new();
        loop {
            let frames = if extra.is_empty() { &mut stack[..] } else { &mut extra[..] };
            let status = native::ffi::cp_session_candidate(
                kind, ty.0, &table.rows, &table.fields, &table.names, &mut v.to_bytes(), frames,
            ).unwrap();
            if status != u32::MAX - 7 {
                assert!(matches!((kind, status), (1, 0..=3) | (2, 0..=2) | (3, 0 | 4)));
                if kind == 3 { self.1.set(frames[0]); }
                if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                    std::eprintln!("K candidate {kind} {} {status}", ty.0);
                }
                return status;
            }
            let size = frames.len()*2;
            extra.resize(size, 0);
        }
    }

    pub(super) fn write(&self, p: &super::Plan, ty: exact_plan::TypesId, v: &super::Value) -> Result<(), exact_core_eval::ValueError> {
        use exact_core_eval::ValueError;
        Err(match self.check(p, 1, ty, v) {
            0 => return Ok(()),
            1 => ValueError::Type,
            2 => ValueError::NonFinite,
            3 => ValueError::StringTooLong,
            n => panic!("write status {n}"),
        })
    }
}

pub(super) fn fold(
    mut writes: Vec<(super::SlotsId, super::Value)>,
    router: Option<super::SlotsId>,
) -> (Vec<(super::SlotsId, super::Value)>, Option<usize>) {
    let ids = writes.iter().map(|(slot, _)| slot.0).collect::<Vec<_>>();
    let mut order = vec![0; writes.len()];
    let key = router.map_or(0, |id| id.0 as u64 + 1);
    let status = native::ffi::cp_session_fold(&ids, key, &mut order).unwrap();
    assert_ne!(status, u64::MAX);
    order.truncate(status as u32 as usize);
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K fold {key} {ids:?} {status} {order:?}");
    }
    let slots = order.into_iter().map(|i| {
        let (id, value) = &mut writes[i as usize];
        (*id, core::mem::take(value))
    }).collect();
    (slots, (status >> 32).checked_sub(1).map(|pos| pos as usize))
}

pub(super) fn access(kind: u32, allowed: bool, linked: bool, book: bool, root: bool, local: bool,
                     slot: u32, fields: &[u64]) -> u32 {
    let code = native::ffi::cp_session_access(kind, allowed, linked, book, root, local,
                                              u64::from(slot), fields).unwrap();
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K access {kind} {code}");
    }
    code
}

pub(super) fn demands(rows: Vec<(usize, super::Demand)>) -> super::BTreeMap<usize, super::Demand> {
    use super::Demand::*;
    if rows.is_empty() { return Default::default(); }
    let table = [Observe, More, Retry, MoreOrRetry, Refresh];
    let (keys, tags): (Vec<_>, Vec<_>) = rows.iter().map(|(id, demand)| {
        (u32::try_from(*id).unwrap(), table.iter().position(|v| v == demand).unwrap() as u8)
    }).unzip();
    let mut order = vec![0; keys.len()];
    let mut out = vec![0; keys.len()];
    let n = native::ffi::cp_session_demands(&keys, &tags, &mut order, &mut out).unwrap() as usize;
    assert!(n <= keys.len());
    out.truncate(n);
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K demands {keys:?} {tags:?} {out:?}");
    }
    out.into_iter().map(|row| ((row >> 32) as usize, table[row as u32 as usize])).collect()
}

pub(super) fn slot_source(local: bool, owned: bool, readable: bool, changed: bool, pending: bool) -> u32 {
    let source = native::ffi::cp_session_slot_source(local, owned, readable, changed, pending).unwrap();
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        let flags = (local as u32) | ((owned as u32) << 1) | ((readable as u32) << 2)
            | ((changed as u32) << 3) | ((pending as u32) << 4);
        std::eprintln!("K slot {flags} {source}");
    }
    source
}

pub(super) fn alias_sources(id: u32, deriving: u32, kind: u32, linked: bool) -> u32 {
    let flags = native::ffi::cp_session_alias(id, deriving, kind, linked).unwrap();
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K alias {id} {deriving} {kind} {} {flags}", linked as u32);
    }
    flags
}

pub(super) fn time_stage(
    current: Option<&crate::live_time::TimeContext>,
    next: Option<&crate::live_time::TimeContext>,
) -> bool {
    let epoch = |ctx: &crate::live_time::TimeContext| ctx.epoch_at_zero.to_bits();
    let offset = |ctx: &crate::live_time::TimeContext| ctx.utc_offset.to_bits();
    let stage = native::ffi::cp_session_time_stage(
        current.is_some(), next.is_none(),
        current.map_or(0, epoch), next.map_or(0, epoch),
        current.map_or(0, offset), next.map_or(0, offset),
        current.map_or(&[][..], |v| v.locale.as_bytes()),
        next.map_or(&[][..], |v| v.locale.as_bytes()),
        current.map_or(&[][..], |v| v.time_zone.as_bytes()),
        next.map_or(&[][..], |v| v.time_zone.as_bytes()),
    ).unwrap();
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K time {} {} {}", current.is_some() as u8, next.is_none() as u8, stage as u8);
    }
    stage
}

#[cfg(not(exact_core_no_std))]
pub(super) fn setting_row(p: &super::Plan, id: super::SlotsId) -> u64 {
    let row = p.slot(id);
    u64::from(id.0) | (u64::from(row.persist) << 32) | (u64::from(row.owner.is_some()) << 33)
}

#[cfg(not(exact_core_no_std))]
pub(super) fn settings(stage: &str, attached: bool, rows: &mut [u64]) -> usize {
    let n = native::ffi::cp_session_settings(attached, u32::try_from(rows.len()).unwrap(), rows).unwrap() as usize;
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() && attached {
        std::eprintln!("K settings {stage} {} {:?}", rows.len(), &rows[..n]);
    }
    n
}

mod viewport { include!("viewport.rs"); }

pub(super) fn initial_viewport(
    space: exact_core::layout_seam::Constraints,
    inputs: &exact_core::layout_seam::SessionInputs, ios: bool,
) -> ([f32;2],exact_core_data::viewport::Sample) {
    let [a,b,c,d] = inputs.insets;
    let host = inputs.viewport_points.map(|p| p.map(f32::to_bits));
    let env = inputs.layout_env.as_ref().map(viewport::env_words);
    let mut result = [0;36];
    assert!(native::ffi::cp_session_viewport(&[space.width,space.height,a,b,c,d],
        host.as_ref().map_or(&[], |p| &p[..]), env.as_ref().map_or(&[], |p| &p[..]),
        inputs.viewport_preferences, inputs.body.points().to_bits(), ios, &mut result).unwrap());
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K viewport {} {} {}", host.is_some() as u8, env.is_some() as u8, result[7]);
    }
    ([result[34],result[35]].map(f32::from_bits), viewport::decode(&result))
}

pub(super) fn layout_points(space: exact_core::layout_seam::Constraints) -> [f32;2] {
    let pair = native::ffi::cp_session_points(space.width, space.height).unwrap();
    [pair as u32,(pair>>32) as u32].map(f32::from_bits)
}

pub(super) fn resize(
    current: &mut exact_core_data::viewport::Sample, next: &[u32], body: f32,
) -> Option<exact_core_data::viewport::Sample> {
    let mut words = viewport::words(current);
    let mut old = [0;34];
    let status = native::ffi::cp_session_resize(body.to_bits(), next, &mut words, &mut old).unwrap();
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K resize {} {status}", next.len());
    }
    match status {
        0 => None,
        1 => { *current=viewport::decode(&words); Some(viewport::decode(&old)) },
        _ => panic!("invalid viewport projection"),
    }
}

pub(super) use viewport::words as sample_words;

pub(super) fn graph(mut facts: [u64;10]) -> [u64;10] {
    let source = facts;
    assert_eq!(native::ffi::cp_session_graph(&mut facts).unwrap(),0);
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K graph {:?} {:?}",source,&facts[..5]);
    }
    facts
}

pub(super) fn initializer(plan: &super::Plan, index: usize, second: bool) -> u32 {
    let row = &plan.slots[index];
    let router = plan.router.map_or(u64::MAX, |r|r.0.into());
    let phase = native::ffi::cp_session_initializer(second,row.owner.is_some(),row.late,
        u32::try_from(index).unwrap(),router).unwrap();
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K init {} {} {} {} {router} {phase}",second as u8,row.owner.is_some() as u8,row.late as u8,index);
    }
    phase
}

pub(super) fn boot_order(
    plan: &super::Plan, data: bool, router: Option<u32>, hold: Option<u32>,
    guard: &alloc::collections::BTreeSet<usize>, order: Vec<usize>,
) -> (Vec<u64>, usize) {
    let optional = |v: Option<u32>| v.map_or(u64::MAX,u64::from);
    let spans: Vec<_> = plan.derives.iter().map(|d|
        (u64::from(d.body.offset)<<32)|u64::from(d.body.len)).collect();
    let resources: Vec<_> = guard.iter().map(|&v| u32::try_from(v).unwrap()).collect();
    let mut ids: Vec<_> = order.into_iter().map(|v| v as u64).collect();
    let mut scratch=vec![0;spans.len()+ids.len()];
    let n=native::ffi::cp_session_boot_order(data,optional(router),optional(hold),
        &plan.code,&spans,&resources,&mut ids,&mut scratch).unwrap();
    assert!(n<=ids.len() as u64);
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K boot order {n} {:?}",ids);
    }
    (ids,n as usize)
}

impl Port {
    fn overrides(
        &self, state: &super::State, size: usize, strict: bool,
        mut load: impl FnMut(usize, &super::Value) -> bool,
    ) -> bool {
        let mut next = 0;
        loop {
            let mut msg = [0; 10];
            msg[..3].copy_from_slice(&[next, size as u64, strict as u64]);
            if self.call(94, &mut msg) != 0 { return false; }
            let rows = &msg[2..2 + msg[1] as usize];
            if !strict && std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                std::eprintln!("K snapshot {} {} {:?}", next, msg[0], rows);
            }
            for &row in rows {
                let value = &state.pending_direct_slots[row as u32 as usize];
                if !load((row >> 32) as usize, value) { return false; }
            }
            if msg[0] == u64::MAX { return true; }
            assert!(msg[0] > next);
            next = msg[0];
        }
    }

    pub(super) fn marked_snapshot(&self, state: &super::State, values: &mut [super::Value]) {
        assert!(self.overrides(state, values.len(), false, |i, value| {
            values[i] = value.clone();
            true
        }));
    }
}

pub(super) fn forward(data: &[u8], msg: &mut [u64; 6]) -> u32 {
    let status = native::ffi::cp_session_forward(data, msg).unwrap();
    if msg[0] == 3 && std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K forward {} {} {} {}", msg[1], msg[2], msg[3], msg[4]);
    }
    status
}

include!("written.rs");

pub(super) fn journal_write<'a>(slot: usize, slots: usize, old: impl FnOnce() -> &'a super::Value, next: &super::Value) -> Option<bool> {
    let result = written(slot,slots,old,next);
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K written {slot} {slots} {}", result.map_or(4, u8::from));
    }
    result
}

mod route_wire {
    use exact_core_eval::routes as exact_route;
    include!("wire.rs");
}

pub(super) fn window_url(
    plan: &super::Plan, routes: Option<&exact_core_eval::routes::Routes>,
    name: &str, args: &mut [super::Value],
) -> Result<(), ()> {
    let arg = args.first().and_then(super::Value::as_str);
    match native::ffi::cp_session_open(name.as_bytes(),routes.is_some(),arg.is_some(),false,false,false).unwrap() {
        0 => return Ok(()),
        2 => return Err(()),
        1 => (),
        code => panic!("window dispatch {code}"),
    }
    let raw = arg.unwrap();
    let plan = route_wire::Wire::plan(plan).and_then(|p| p.current(&routes.unwrap().table)).map_err(|_| ())?;
    let size = plan.0.len() + 4096 + raw.len() * 16;
    route_wire::width(size).map_err(|_| ())?;
    let mut arena = vec![0;size];
    loop {
        let handle = native::ffi::cp_session_url(&plan.0,raw.as_bytes(),&mut arena).unwrap();
        if handle == u32::MAX {
            route_wire::width(arena.len()*2).map_err(|_| ())?;
            arena.resize(arena.len()*2,0);
            continue;
        }
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K window url {raw:?} {}", u8::from(handle!=0));
        }
        if handle == 0 { return Err(()); }
        let start=handle as usize;
        let bytes: Vec<_> = arena[start+1..start+1+arena[start] as usize].iter().map(|&v|v as u8).collect();
        args[0] = super::Value::str(core::str::from_utf8(&bytes).unwrap());
        return Ok(());
    }
}

pub(super) fn retain_window(name:&str, reset:bool, guards:bool) -> bool {
    native::ffi::cp_session_open(name.as_bytes(),false,false,true,reset,guards).unwrap()!=3
}

include!("answer_pages.rs");

pub(super) fn answer_order(
    select: u32, plan: &super::Plan, owed: &[(crate::WorkTarget,u64,exact_core_data::Failure)],
    live: Option<crate::WorkTarget>,
) -> Vec<u64> {
    use crate::WorkTarget;
    let targets:Vec<u64>=owed.iter().map(|row|&row.0).chain(live.as_ref()).map(|target| match *target {
        WorkTarget::Resource(i) => (1u64<<32) | u64::from(u32::try_from(i).unwrap()),
        WorkTarget::Member { family, .. } => (2u64<<32) | u64::from(u32::try_from(family).unwrap()),
        WorkTarget::Mutation { .. } => 0,
    }).collect();
    if targets.is_empty() { return Vec::new(); }
    let mut order=vec![0;targets.len()];
    let n=native::ffi::cp_session_answers(select,live.is_some(),&page_bytes(plan),&targets,&mut order).unwrap();
    assert!(n as usize<=targets.len());
    order.truncate(n as usize);
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K answer {} {:?} {:?}", live.is_some() as u8, targets,order);
    }
    order
}

// The graph API writes woken reader ids into a BTreeSet. Drain each
// callback's loan into the session owner before choosing another id.
pub(super) struct Agenda(Port);

impl Agenda {
    fn request(port:&Port, op:u32, input:u64, ids:&[u64]) -> Result<u64,super::CoreFault> {
        let mut msg=[0u64;10];
        msg[0]=input;
        let status=port.0.borrow_mut().send(0,op,&[],ids,&mut msg).unwrap();
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K agenda {op} {input} {ids:?} {status} {}",msg[0]);
        }
        match status {
            0=>Ok(msg[0]),
            6=>Err(super::CoreFault::AllocationRefused),
            _=>Err(super::CoreFault::InvalidPlan),
        }
    }

    pub(super) fn begin(port:&Port,n:usize) -> Result<Self,super::CoreFault> {
        Self::request(port,103,n as u64,&[])?;
        Ok(Self(port.clone()))
    }
    pub(super) fn next(&self,woken:&mut super::BTreeSet<usize>) -> Result<Option<usize>,super::CoreFault> {
        let mut ids=[0u64;64];
        let mut n=0;
        for id in core::mem::take(woken) {
            ids[n]=id as u64;
            n+=1;
            if n==ids.len() {
                Self::request(&self.0,104,0,&ids)?;
                n=0;
            }
        }
        if n>0 { Self::request(&self.0,104,0,&ids[..n])?; }
        let id=Self::request(&self.0,105,0,&[])?;
        Ok((id!=u64::MAX).then_some(id as usize))
    }
    pub(super) fn defer(&self,id:usize) -> Result<(),super::CoreFault> {
        Self::request(&self.0,106,0,&[id as u64]).map(drop)
    }
    pub(super) fn resume(&self) -> Result<(),super::CoreFault> {
        Self::request(&self.0,107,0,&[]).map(drop)
    }
}

impl Drop for Agenda {
    fn drop(&mut self) {
        Self::request(&self.0,108,0,&[]).expect("close pending binding set");
    }
}

pub(super) fn region_changes(input:impl ExactSizeIterator<Item=usize>,tick:bool,clock:usize,
    reads:Option<&super::BTreeSet<usize>>
) -> Result<(super::BTreeSet<usize>,bool),super::CoreFault> {
    let mut keys=Vec::new();
    keys.try_reserve_exact(input.len()+1).map_err(|_|super::CoreFault::AllocationRefused)?;
    keys.extend(input.map(|v| v as u64));
    let raw=std::env::var_os("CP_TRACE_NUMBERS").map(|_| keys.clone());
    keys.push(0);
    let len=native::ffi::cp_session_changes(&mut keys,tick,clock as u64).unwrap();
    if len==u32::MAX {return Err(super::CoreFault::InvalidPlan);}
    keys.truncate(len as usize);
    let mut at=0u32;
    if let Some(reads)=reads {
        let mut page=[0u64;32];
        while at<len {
            let from=keys[at as usize] as usize;
            let mut size=0;
            for id in reads.range(from..).take(page.len()) {
                page[size]=*id as u64;
                size+=1;
            }
            let next=native::ffi::cp_session_probe(&keys,at,&page[..size]).unwrap();
            assert!(next>at);
            at=next;
        }
    }
    let hit=at==u32::MAX;
    if let Some(mut raw)=raw {
        if tick { raw.push(clock as u64); }
        let ids=reads.map(|set|set.iter().copied().collect::<Vec<_>>()).unwrap_or_default();
        std::eprintln!("K region change {raw:?} {keys:?} {ids:?} {}",hit as u8);
    }
    Ok((keys.into_iter().map(|k|k as usize).collect(),hit))
}

// Limit the loan before materializing any canonical bytes. Large
// collections and deep payloads stay on the generic evaluator path.
fn fits_loan(v:&super::Value, left:&mut usize, depth:u32) -> bool {
    use super::Value;
    let n=match v {
        Value::Unit|Value::Option(_)=>1,
        Value::Bool(_)=>2,
        Value::Number(_)=>9,
        Value::List(_)|Value::Record(_)=>5,
        _=>5+v.text_len(),
    };
    if depth==0 || n>*left {return false;}
    *left-=n;
    match v {
        Value::Option(Some(inner))=>fits_loan(inner,left,depth-1),
        Value::List(items)|Value::Record(items)=>items.len()<=*left && items.iter().all(|v|fits_loan(v,left,depth-1)),
        _=>true,
    }
}

pub(super) fn value_action(
    plan:&super::Plan, state:&super::State, id:super::ActionsId,
    params:&[super::Value], writes:&mut Vec<(super::SlotsId,super::Value)>,
) -> bool {
    use super::{SlotsId,Value};
    let row=&plan.actions[id.0 as usize];
    let code=plan.code(row.body);
    let mut keys=[0u64;320];
    let mut used=row.writes.len as usize;
    if used>256 {return false;}
    for (dst,write) in keys.iter_mut().zip(row.writes.iter()) {
        *dst=u64::from(plan.write(write).slot.0);
    }
    let mut input=Vec::new();
    let mut stores=[0;768];
    let mut output=[0;2310];
    let mut left=2304;
    for attempt in 0..=32 {
        let mut msg=[id.0 as u64,plan.actions.len() as u64,row.params.len as u64,
                     params.len() as u64,plan.slots.len() as u64,row.writes.len as u64];
        let status=native::ffi::cp_session_values(code,&input,&keys[..used],&mut msg,&mut stores,&mut output).unwrap();
        if status==15 && attempt<32 {
            let key=msg[0];
            let index=key as u32;
            let literal;
            let v=match key>>32 {
                2=>{
                    let Some(text)=plan.strings.get(index as usize) else {return false};
                    if text.len()>left {return false;}
                    literal=Value::str(text);
                    &literal
                }
                6=>{
                    let Some(slot)=state.graph.slots.get(index as usize) else {return false};
                    if slot.cell.is_none() {return false;}
                    state.session_port.as_ref().unwrap()
                        .direct(SlotsId(index),&state.pending_direct_slots).unwrap_or(&slot.value)
                }
                9=>{
                    let Some(param)=params.get(index as usize) else {return false};
                    param
                }
                _=>return false,
            };
            if !fits_loan(v,&mut left,32) {return false;}
            input.extend(v.to_bytes());
            keys[used]=key;
            keys[used+1]=input.len() as u64;
            used+=2;
            continue;
        }
        if status!=0 {return false;}
        let port=state.session_port.as_ref().unwrap();
        let mut begin=0;
        let mut staged=Vec::new();
        for entry in stores[..3*msg[0] as usize].chunks_exact(3) {
            let end=entry[1] as usize;
            let Ok(value)=Value::from_bytes(&output[begin..end]) else {return false};
            staged.push((SlotsId(entry[0] as u32),value,entry[2] as u32));
            begin=end;
        }
        assert_eq!(begin,msg[1] as usize);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K value {} {attempt} {} {:?}",id.0,msg[0],&output[..begin]);
        }
        for (slot,value,pc) in staged {
            writes.push((slot,value));
            port.store_pc(slot,pc);
        }
        return true;
    }
    false
}
