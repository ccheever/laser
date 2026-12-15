"""Observe the Rust fixture's real hook entries, panic exits and delivery."""
import os
from pathlib import Path

src = Path(os.environ['RUST_TREE']) / 'game/core/tests/boundary.rs'
s = src.read_text()
assert s.count('#[test]') == 3
s = s.replace('struct Probe {', 'struct Probe {\n    trace_id: u32,')
start = s.index('        probe.ticks.push')
end = s.index('\n    }', start)
original = s[start:end]
s = s[:start] + '''
        if probe.trace_id == 0 {
            use std::sync::atomic::{AtomicU32, Ordering};
            static NEXT: AtomicU32 = AtomicU32::new(1);
            probe.trace_id = NEXT.fetch_add(1, Ordering::Relaxed);
        }
        let attempt = catch_unwind(AssertUnwindSafe(|| {
''' + original + '''
        }));
        let exit = match &attempt {
            Ok(()) => 0,
            Err(p) => {
                let message = p.downcast_ref::<String>().map(String::as_str)
                    .or_else(|| p.downcast_ref::<&str>().copied()).unwrap();
                if message.contains("read-only") { 1 }
                else if message == "the hook panics" { 2 }
                else { panic!("unexpected failure {message}") }
            }
        };
        let label = local_label(probe.trace_id);
        record(&[10, label, w.tick().0, w.hz() as u64, w.dt().to_bits() as u64,
                 probe.write as u64, probe.panic as u64, exit, probe.ticks.len() as u64,
                 *probe.ticks.last().unwrap()]);
        if let Err(p) = attempt { std::panic::resume_unwind(p); }
''' + s[end:]
s = s.replace('        DROPS.with(|d| d.set(d.get() + 1));',
              '''        record(&[11, std::thread::panicking() as u64]);
        DROPS.with(|d| d.set(d.get() + 1));''')
s = s.replace('    ticks.push(u64::MAX);', '''    record(&[12, ticks.len() as u64]);
    record(&ticks);
    ticks.push(u64::MAX);''')
Path('resources.rs').write_text(s + '\n' + Path(__file__).with_name('resources.rs').read_text())
