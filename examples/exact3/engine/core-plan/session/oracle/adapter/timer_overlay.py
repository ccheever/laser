"""Lend evaluator code while retaining both timer images in CpSession."""
from pathlib import Path
import shutil


def install_table(state, directory, replace, *, session_abi=False):
    shutil.copyfile(Path(__file__).with_name("timer_bridge.rs"), directory / "timer_bridge.rs")
    timers = directory / "timers.rs"

    def swap(path, old, new):
        source = path.read_text()
        assert source.count(old) == 1, (path, old)
        path.write_text(source.replace(old, new))

    swap(state, "timers: Vec<timers::TimerSlot>,", "timers: Box<[timers::TimerSlot]>,")
    swap(state, "timer_updates: Vec<timers::TimerUpdate>,", "timer_updates: port::TimerBatch,")
    swap(state, "None => (Vec::new(), Vec::new(), None),",
         "None => (Vec::new(), port::TimerBatch::default(), None),")
    swap(directory / "settlement.rs",
         "                .map_err(|e| refuse(e, CoreFault::InvalidPlan))?\n            } else {\n                Vec::new()\n            };",
         "                .map_err(|e| refuse(e, CoreFault::InvalidPlan))?\n            } else {\n                port::TimerBatch::default()\n            };")
    replace(timers, "    pub(super) words: [u64; 7],", "    pub(super) armed: bool,", "")
    replace(timers, "    pub(super) fn project(", "pub(super) fn init<", """    pub(super) fn project(&mut self, words: [u64;7]) {
        self.armed = words[0] != 0;
        self.next_ms = f64::from_bits(words[3]);
    }
}

""")
    replace(timers, "        let mut slot = TimerSlot {", "    let pending = gate_step", """        slots.push(TimerSlot {gate, key, armed: false, next_ms: 0.});
    }
    let port = state.session_port.as_ref().unwrap();
    let mut msg = [0;10];
    msg[0] = p.timers.len() as u64;
    assert_eq!(port.call(129, &mut msg), 0);
    for (index, (slot, r)) in slots.iter_mut().zip(&p.timers).enumerate() {
        let mut words = [0;7];
        assert_eq!(k::cp_clocks_init(flags(r), r.interval_ms, state.now_ms, &mut words), Ok(0));
        port.timer_adjust(index, &words);
        slot.project(words);
    }
    state.timers = slots.into_boxed_slice();
""")
    swap(timers, "Result<Vec<TimerUpdate>, ActionError>", "Result<port::TimerBatch, ActionError>")
    swap(timers, "0 => return Ok(Vec::new()),", "0 => return Ok(port::TimerBatch::default()),")
    swap(timers, "    let mut updates = Vec::new();",
         "    let port = state.session_port.as_ref().unwrap();\n    let updates = port::TimerBatch::begin(port);")
    swap(timers, "        match k::cp_gate_step(",
         "        let (live, prior) = port.timer_view(index);\n        match k::cp_gate_step(")
    swap(timers, "            &s.text,\n            &s.words,", "            &prior,\n            &live,")
    replace(timers, "            0 => updates.push(TimerUpdate {", "            4 => (),", """            0 => {
                let mut row = [0;7];
                let mut bytes = vec![0; text.len()];
                assert_eq!(k::cp_clocks_apply(&words, text, &mut row, &mut bytes), Ok(0));
                updates.push(index, &row, &bytes);
            }
""")
    replace(timers, "    Ok(updates)", "pub(super) fn due(", """    Ok(updates.seal())
}

pub(super) fn apply(timers: &mut [TimerSlot], updates: port::TimerBatch) {
    updates.publish(timers);
}

""")
    swap(timers, "[s.words[0], s.words[3], u64::from(r.wait)]",
         "[u64::from(s.armed), s.next_ms.to_bits(), u64::from(r.wait)]")
    replace(timers, "    let nominal = slot.next_ms;", "    let mut frame = [0; 5];", """    let port = state.session_port.as_ref().unwrap();
    let (mut advanced, key) = port.timer_view(index);
    let nominal = f64::from_bits(advanced[3]);
    if k::cp_clocks_step(f, ms, live, session.now_ms, cutoff, &mut advanced).unwrap() != 0 {
        return Err(ActionError::ClockOutOfRange);
    }
    port.timer_adjust(index, &advanced);
    slot.project(advanced);
""")
    swap(timers, "        assert_eq!(\n            k::cp_clocks_finish(",
         """        let port = state.session_port.as_ref().unwrap();
        let (mut words, text) = port.timer_view(index);
        assert_eq!(
            k::cp_clocks_finish(""")
    swap(timers, "                &slot.text,\n                &mut slot.words",
         "                &text,\n                &mut words")
    # The session's reschedule op 53 already replaces the standalone helper.
    replace(timers, "        slot.project();\n    }\n    result", "#[cfg(test)]\nmod tests",
            """        port.timer_adjust(index, &words);
        slot.project(words);
    }
    result
}

""")

    # The standalone clock library supplies the prefix writer. The
    # whole session can also encode the typed ActionError detail.
    if not session_abi:
        return
    shutil.copyfile(Path(__file__).with_name("timer_wire.rs"), directory / "timer_wire.rs")
    replace(timers, "        .map_err(|e| {\n            let detail = format!(", "    apply(&mut state.timers, pending);",
            "        .map_err(timer_boot_error)?;\n")
    with timers.open("a") as out:
        out.write("""
type TimerActionError = ActionError;
include!("timer_wire.rs");

fn timer_boot_error(error: ActionError) -> String {
    let (words, text) = timer_wire(&error);
    let mut dst = vec![0; 128];
    loop {
        let n = k::cp_timer_boot_error(&words, text.as_bytes(), &mut dst).unwrap();
        if n == u32::MAX - 2 {
            dst.resize(dst.len() * 2, 0);
            continue;
        }
        assert!(n as usize <= dst.len());
        dst.truncate(n as usize);
        return String::from_utf8(dst).unwrap();
    }
}
""")
