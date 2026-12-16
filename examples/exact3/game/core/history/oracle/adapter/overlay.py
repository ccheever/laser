"""Install native K calls in a scratch copy. Keep the tests byte identical."""
import os
from pathlib import Path
import shutil
import sys

work = Path(sys.argv[1]).resolve()
reference = Path(os.environ['RUST_TREE'])
root = work / 'integrated'
shutil.copytree(reference, root, symlinks=True)
src = root / 'game/core/src'
with (src / 'lib.rs').open('a') as f:
    f.write('''
#[allow(unsafe_code, unused_imports, dead_code)]
mod history {
    #[link(name = "history", kind = "static")]
    extern "C" {}
    include!(env!("HISTORY_ABI"));
}
''')


def replace(old, new):
    global s
    assert s.count(old) == 1, old
    s = s.replace(old, new)


def section(start, end, new):
    a = s.index(start)
    b = s.index(end, a)
    replace(s[a:b], new)


p = src / 'sim.rs'
s = p.read_text()
replace('use crate::hier::Epochs;', 'use crate::history as k;\nuse crate::hier::Epochs;')
section('        fn decode<G: Game>(', '            let mut r = Reader::evolving(bytes, wire);',
        Path(__file__).with_name('scalars.rs').read_text())
replace('encode_args: |a, w| args::<G>(a).encode(w),', 'encode_args: encode::<G>,')
replace('self.confirmed.checked_sub(1).map(Tick)', '''match k::gc_sim_confirmed_through(self.confirmed).unwrap() {
            u64::MAX => None,
            at => Some(Tick(at)),
        }''')
section('if through.0 >= self.world.tick', '        Ok(())', '''let r = k::gc_sim_confirm(self.world.tick, self.confirmed, through.0).unwrap();
        if r.status != 0 {
            return Err(Refused::ConfirmAhead { through, now: Tick(r.value) });
        }
        self.confirmed = r.value;
''')
section('        self.paused = self.args_paused;', '\n    }', '''        let mut state = k::gc_history_preview(self.world.tick, self.args_paused,
                                                self.folded, &[], &[]).unwrap();
        for part in self.queued.chunks(256) {
            let mut ticks = [0; 256];
            let mut bits = [0; 256];
            for (i, (tick, _, paused)) in part.iter().enumerate() {
                ticks[i] = tick.0;
                bits[i] = u8::from(*paused);
            }
            state = k::gc_history_preview(self.world.tick, state.paused, state.folded,
                                           &ticks[..part.len()], &bits[..part.len()]).unwrap();
        }
        self.paused = state.paused;
        self.folded = state.folded;''')
section('    fn unpaused_steps(', '    fn step_settings(', Path(__file__).with_name('step.rs').read_text() + '\n')
replace('            scopes.bake = (calls.look_bake)().map_err(SimError::InitialContent)?;',
        Path(__file__).with_name('bake.rs').read_text())
section('        if let Some(install) = resources {', '    /// A simulation over a world',
        Path(__file__).with_name('setup.rs').read_text() + '\n')
section('        self.changing("`edit`"', '    /// The last tick that can no longer',
        Path(__file__).with_name('edit.rs').read_text() + '\n')
section('let last = !go', '                #[cfg(all(test', '''let frame = k::gc_history_frame(n - i, go, ticked, paused, report.is_some()).unwrap();
            let last = frame.last;
            if frame.present {
''')
replace('} else if ticked {', '} else if frame.rig {')
section('if delivery.lifetime != self.lifetime', '        let seeded = work.fault(Fault::DeliverUnconfirmed);',
        '''let work = self.world.store.work();
        let sealed = self.fork.is_some() && !work.fault(Fault::ForkDelivers);
        match k::gc_history_delivery_gate(delivery.lifetime == self.lifetime,
            sealed && !work.fault(Fault::ForkTakes), policy == Policy::Staged).unwrap() {
            9 => return Err(Refused::DeliveryOtherHistory),
            10 => return Ok(Vec::new()),
            0 => (),
            _ => unreachable!(),
        }
''')
section('        let (messages, cues) = self.world.outbox.get_mut().take(confirmed);',
        '\n    }', Path(__file__).with_name('mail.rs').read_text())
replace('match (store, self.poison) {', '''match k::gc_history_whole(store.is_some(), self.poison.is_some()).unwrap() {''')
replace('(Some((what, component)), _) => panic!(', '''2 => {
                let (what, component) = store.unwrap();
                panic!(''')
replace('),\n            (None, Some(call)) => {', ''')},
            1 => {
                let call = self.poison.unwrap();''')
replace("(None, None) => {}", "0 => {}, _ => unreachable!()")
p.write_text(s)
p = src / 'checkpoints.rs'
s = p.read_text()
replace('retain(|e| e.1 > through)', 'retain(|e| k::gc_history_keep_input(e.1.0, through.0).unwrap())')
section('    fn apply(&mut self, state: &State, pages: bool)', '    #[cfg(debug_assertions)]\n    pub(crate) fn order_copy',
        Path(__file__).with_name('apply.rs').read_text())
section('if checkpoint.lifetime != self.lifetime', '        let watched', '''let trace = self.trace.borrow();
        let r = k::gc_history_restore_check(checkpoint.lifetime == self.lifetime, trace.active,
            trace.generation as u64, checkpoint.state.recording as u64,
            checkpoint.state.tick, self.confirmed).unwrap();
        drop(trace);
        match r.status {
            1 => return Err(Refused::RestoreOtherHistory),
            2 => return Err(Refused::RestoreOtherRecording),
            3 => return Err(Refused::RestoreConfirmed { checkpoint: checkpoint.tick(), confirmed: Tick(r.value) }),
            0 => (),
            _ => unreachable!(),
        }
        let (origin, prior) = self.restored_view.as_ref()
            .map(|(origin, tick)| (*origin == checkpoint.presentation, tick.0)).unwrap_or_default();
        let same_view_state = k::gc_history_same_view(checkpoint.presentation == self.presentation,
            origin, prior, r.value, self.tick().0, self.view_edits, checkpoint.view_edits).unwrap();
''')
replace('bytes += cost;\n                if bytes > budget.bytes {', '''let r = k::gc_history_charge(bytes, cost, budget.bytes).unwrap();
                assert!(r.status != 6, "attempt to add with overflow");
                bytes = r.value;
                if r.status != 0 {''')
p.write_text(s)
(src.parent / 'examples/physics_baseline.rs').write_text('''
#[allow(unsafe_code, unused_imports, dead_code)]
mod history {
    #[link(name = "history", kind = "static")]
    extern "C" {}
    include!(env!("HISTORY_ABI"));
}
#[no_mangle]
pub extern "C" fn run(ticks: u32) -> u64 {
    history::gc_physics_baseline(ticks).unwrap()
}
''')
for test in (root / 'game').rglob('*.rs'):
    if 'tests' in test.parts or test.name.endswith('_tests.rs'):
        assert test.read_bytes() == (reference / test.relative_to(root)).read_bytes()
p = src / 'sim/types.rs'
s = p.read_text()
replace('#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Data)]',
        '#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]')
s += '\n' + Path(__file__).with_name('identity.rs').read_text()
replace('pub struct Lifetime(Rc<()>);', 'pub struct Lifetime(pub(super) u64, std::marker::PhantomData<Rc<()>>);')
replace('Lifetime(Rc::new(()))', '''thread_local! {
            static SERIAL: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
        }
        let stamp = crate::history::gc_history_successor(SERIAL.get()).unwrap();
        assert_ne!(stamp, 0, "lifetime space exhausted");
        SERIAL.set(stamp);
        Lifetime(stamp, std::marker::PhantomData)''')
replace('Rc::ptr_eq(&self.0, &other.0)', 'crate::history::gc_history_equal(self.0, other.0).unwrap()')
replace('Self::Content(e) => crate::content::display(e, f)', '''Self::Content(e) => {
                #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
                let detail = "";
                #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
                let detail = &e.to_string();
                render_content(f, e.data.code, detail, cfg!(all(target_arch = "wasm32", not(debug_assertions))))
            }''')
replace('f.write_str("Lifetime")', 'render(f, 10, 0, 0, "")')
section('write!(\n            f,\n            "a fork would copy', '\n    }', 'render(f, 9, self.bytes, self.budget, self.capability)')
section('Self::PressLimit { player, action } =>', '\n        }\n    }', '''Self::PressLimit { player, action } => render(f, 1, player.0 as u64, 0, action),
            Self::InputBeforeNow { at, now } => render(f, 2, at.0, now.0, ""),
            Self::RestoreConfirmed { checkpoint, confirmed } => render(f, 3, checkpoint.0, confirmed.0, ""),
            Self::RestoreOtherHistory => render(f, 4, 0, 0, ""),
            Self::RestoreOtherRecording => render(f, 5, 0, 0, ""),
            Self::ConfirmAhead { through, now } => render(f, 6, through.0, now.0, ""),
            Self::DeliveryOtherHistory => render(f, 7, 0, 0, ""),
            Self::Arguments(error) => match *error {
                DecodeError::End { at } => render(f, 11, at as u64, 0, ""),
                DecodeError::Invalid { at, what } => render(f, 12, at as u64, 0, what),
                DecodeError::UnknownField { ty, tag } => render(f, 13, ty, tag.into(), ""),
                DecodeError::MissingField { ty, tag } => render(f, 14, ty, tag.into(), ""),
                DecodeError::UnknownVariant { ty, tag } => render(f, 15, ty, tag.into(), ""),
                DecodeError::TooLong { capacity, len } => render(f, 16, capacity as u64, len as u64, ""),
                DecodeError::Reshaped { ty } => render(f, 17, ty, 0, ""),
            },''')
p.write_text(s + '\n' + Path(__file__).with_name('render.rs').read_text())

from track import instrument
instrument(work, src)
