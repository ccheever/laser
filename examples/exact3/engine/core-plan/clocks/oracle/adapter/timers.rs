use super::*;
use crate::clock_abi as k;
use exact_plan::TimersRow;

pub(super) const FIRE_LIMIT: usize = 4096;
#[cfg(test)]
const FRAME_MS: f64 = 1000.0 / 60.0;

fn flags(row: &TimersRow) -> u32 {
    u32::from(row.frame)
        | u32::from(row.once) << 1
        | u32::from(row.change) << 2
        | u32::from(row.gated) << 3
        | u32::from(row.keyed) << 4
}

pub(super) fn virtual_frame(base: f64, n: u64) -> f64 {
    k::cp_clocks_virtual_frame(base, n).unwrap()
}

pub(super) fn row_interval(row: &TimersRow) -> f64 {
    k::cp_clocks_interval(flags(row), row.interval_ms).unwrap()
}

pub(super) fn beat_after(beat: f64, interval: f64, t: f64) -> f64 {
    k::cp_clocks_beat_after(beat, interval, t).unwrap()
}

#[derive(Clone)]
pub(super) struct TimerSlot {
    gate: Vec<Step>,
    key: Vec<Step>,
    words: [u64; 7],
    text: Vec<u8>,
    pub(super) armed: bool,
    pub(super) next_ms: f64,
}

impl TimerSlot {
    // Views read by state/hooks.rs and the original tests.
    fn project(&mut self) {
        self.armed = self.words[0] != 0;
        self.next_ms = f64::from_bits(self.words[3]);
    }
}

pub(super) struct TimerUpdate {
    value: Value,
    index: usize,
    words: [u64; 7],
    text: Vec<u8>,
}

pub(super) fn init<const DATA: bool>(
    p: &Plan,
    lower: fn(&[u8]) -> Result<Vec<Step>, String>,
    state: &mut State,
    questions: &BTreeMap<usize, exact_core_data::Question>,
) -> Result<(), String> {
    if k::cp_clocks_batch(p.timers.len() as u64, true, state.run.is_some()).unwrap() == 0 {
        return Ok(());
    }
    let mut slots = Vec::with_capacity(p.timers.len());
    for r in &p.timers {
        let f = flags(r);
        let req = k::cp_clocks_requests(f, true).unwrap();
        let gate = if req & 1 != 0 {
            lower(p.code(r.gate))?
        } else {
            Vec::new()
        };
        let key = if req & 2 != 0 {
            lower(p.code(r.key))?
        } else {
            Vec::new()
        };
        let mut slot = TimerSlot {
            gate,
            key,
            words: [0; 7],
            text: Vec::new(),
            armed: false,
            next_ms: 0.,
        };
        assert_eq!(
            k::cp_clocks_init(f, r.interval_ms, state.now_ms, &mut slot.words),
            Ok(0)
        );
        slot.project();
        slots.push(slot);
    }
    state.timers = slots;
    let pending = gate_step::<DATA>(p, state, &BTreeMap::new(), Some(questions), state.now_ms)
        .map_err(|e| {
            let (kind, detail) = match e {
                ActionError::MissingRouter => (0, String::new()),
                ActionError::Trap(Trap::NonFiniteKey { pc: 0 }) => (1, String::new()),
                ActionError::Trap(Trap::TypeMismatch {
                    pc: 0,
                    op: Opcode::Return,
                }) => (2, String::new()),
                ActionError::Trap(cause) => (3, format!("{cause:?}")),
                _ => unreachable!("gate_step returns only MissingRouter or Trap"),
            };
            let length = k::cp_clocks_boot_message(kind, detail.as_bytes(), &mut []).unwrap();
            let mut msg = vec![0; length as usize];
            assert_eq!(
                k::cp_clocks_boot_message(kind, detail.as_bytes(), &mut msg),
                Ok(length)
            );
            String::from_utf8(msg).unwrap()
        })?;
    apply(&mut state.timers, pending);
    Ok(())
}

pub(super) fn gate_step<const DATA: bool>(
    p: &Plan,
    state: &State,
    changes: &BTreeMap<usize, Value>,
    questions: Option<&BTreeMap<usize, exact_core_data::Question>>,
    now_ms: f64,
) -> Result<Vec<TimerUpdate>, ActionError> {
    match k::cp_clocks_batch(state.timers.len() as u64, false, state.run.is_some()).unwrap() {
        0 => return Ok(Vec::new()),
        6 => return Err(ActionError::MissingRouter),
        _ => (),
    }
    let run = state.run.unwrap();
    let mut updates = Vec::new();
    'rows: for (index, (r, s)) in p.timers.iter().zip(&state.timers).enumerate() {
        let f = flags(r);
        let mut scope = Image::<DATA>::new(state, changes);
        scope.questions = questions;
        let mut phase = 0;
        let mut gate_code = (0, 0);
        let mut v = Value::Unit;
        let mut failure = None;
        let gate = loop {
            let cmd =
                k::cp_clocks_eval(f, phase, gate_code.0, gate_code.1, failure.is_some()).unwrap();
            let code = match cmd & 255 {
                1 => &s.gate,
                2 => &s.key,
                3 => break cmd & 256 != 0,
                4 => continue 'rows,
                5 => return Err(ActionError::Trap(failure.unwrap())),
                _ => unreachable!(),
            };
            phase = cmd;
            match run(code, p, &mut scope) {
                Ok(Value::Bool(b)) if phase == 1 => gate_code = (3, u64::from(b)),
                Ok(_) if phase == 1 => gate_code = (4, 0),
                Ok(value) => v = value,
                Err(err) => failure = Some(err),
            }
        };
        let (tag, bits, text) = match &v {
            Value::Number(x) => (2, x.to_bits(), &[][..]),
            Value::Bool(x) => (3, u64::from(*x), &[][..]),
            other => other
                .as_str()
                .map_or((4, 0, &[][..]), |s| (1, 0, s.as_bytes())),
        };
        let mut words = [0; 7];
        match k::cp_gate_step(
            f,
            r.interval_ms,
            now_ms,
            state.change_key.is_some(),
            state.change_key.unwrap_or_default(),
            gate,
            tag,
            bits,
            text,
            &s.text,
            &s.words,
            &mut words,
        )
        .unwrap()
        {
            0 => updates.push(TimerUpdate {
                index,
                words,
                text: vec![0; text.len()],
                value: v,
            }),
            4 => (),
            2 => return Err(ActionError::Trap(Trap::NonFiniteKey { pc: 0 })),
            3 => {
                return Err(ActionError::Trap(Trap::TypeMismatch {
                    pc: 0,
                    op: Opcode::Return,
                }))
            }
            status => panic!("invalid clock descriptor {status}"),
        }
    }
    Ok(updates)
}

pub(super) fn apply(timers: &mut [TimerSlot], updates: Vec<TimerUpdate>) {
    for mut u in updates {
        let slot = &mut timers[u.index];
        let src = u.value.as_str().unwrap_or_default().as_bytes();
        assert_eq!(
            k::cp_clocks_apply(&u.words, src, &mut slot.words, &mut u.text),
            Ok(0)
        );
        slot.text = u.text;
        slot.project();
    }
}

pub(super) fn due(timers: &[TimerSlot], plan: &Plan) -> Option<(f64, usize)> {
    let rows: Vec<_> = timers
        .iter()
        .zip(&plan.timers)
        .flat_map(|(s, r)| [s.words[0], s.words[3], u64::from(r.wait)])
        .collect();
    let i = k::cp_clocks_due(&rows).unwrap() as usize;
    timers.get(i).map(|s| (s.next_ms, i))
}

pub(super) fn step<const DATA: bool, const SELECT: u32>(
    session: &mut Session<DATA, SELECT>,
    index: usize,
    live: bool,
    cutoff: f64,
) -> Result<Vec<SlotsId>, ActionError> {
    let row = &session.plan.timers[index];
    let (f, ms, action) = (flags(row), row.interval_ms, row.action);
    let state = session.state.as_mut().ok_or(ActionError::MissingRouter)?;
    let slot = &mut state.timers[index];
    let nominal = slot.next_ms;
    if k::cp_clocks_step(f, ms, live, session.now_ms, cutoff, &mut slot.words).unwrap() != 0 {
        return Err(ActionError::ClockOutOfRange);
    }
    slot.project();
    let advanced = slot.words;
    let key = slot.text.clone();
    let mut frame = [0; 5];
    assert_eq!(
        k::cp_clocks_invoke(
            &mut frame,
            true,
            state.change_key.is_some(),
            state.change_key.unwrap_or_default().to_bits(),
            nominal.to_bits()
        ),
        Ok(0)
    );
    state.change_key = (frame[3] != 0).then(|| f64::from_bits(frame[4]));
    let result = session.invoke(action, &[], Context::default(), |_, _| Ok(()));
    assert_eq!(k::cp_clocks_invoke(&mut frame, false, false, 0, 0), Ok(0));
    if let Some(state) = session.state.as_mut() {
        state.change_key = (frame[3] != 0).then(|| f64::from_bits(frame[4]));
        let slot = &mut state.timers[index];
        assert_eq!(
            k::cp_clocks_finish(
                f,
                ms,
                live,
                result.is_ok(),
                nominal,
                session.now_ms,
                cutoff,
                &advanced,
                &key,
                &slot.text,
                &mut slot.words
            ),
            Ok(0)
        );
        slot.project();
    }
    result
}

pub(super) fn reschedule_live(
    row: &TimersRow,
    slot: &mut TimerSlot,
    nominal: f64,
    done: f64,
    cutoff: f64,
) {
    assert_eq!(
        k::cp_reschedule_live(
            flags(row),
            row.interval_ms,
            nominal,
            done,
            cutoff,
            &mut slot.words
        ),
        Ok(0)
    );
    slot.project();
}
