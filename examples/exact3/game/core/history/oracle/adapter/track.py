"""Install a per-entry bypass switch in the scratch ABI for the audit."""
from pathlib import Path
import re


def instrument(work, src):
    sources = [src / p for p in ('checkpoints.rs', 'sim.rs', 'sim/types.rs')]
    entries = sorted({fn for p in sources for fn in
                      re.findall(r'\b(?:k|crate::history)::(gc_\w+)\(', p.read_text())})
    assert 0 < len(entries) < 64
    (work / 'entries').write_text('\n'.join(entries) + '\n')
    abi = (work / 'abi/history.rs').read_text()
    abi = abi.replace('pub mod ffi {', 'pub mod ffi { use super::{SKIP, SEEN, Ordering};')
    for i, name in enumerate(entries):
        # The default value here is exactly what an early return would expose.
        # Mark a hit only after the actual native call, never at wrapper entry.
        call = re.search(rf'    let st = unsafe \{{ laser_{name}\(.*?\) \}};', abi)
        assert call, name
        before = f'''    if SKIP.load(Ordering::Relaxed) == {i} {{ return Ok(out_ret); }}
'''
        after = f'''
    if SKIP.load(Ordering::Relaxed) != usize::MAX {{
        SEEN.fetch_or(1_u64 << {i}, Ordering::Relaxed);
    }}'''
        abi = abi[:call.start()] + before + call[0] + after + abi[call.end():]
    abi += '''
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
static SKIP: AtomicUsize = AtomicUsize::new(usize::MAX);
static SEEN: AtomicU64 = AtomicU64::new(0);
pub fn history_audit_begin(skip: usize) {
    SEEN.store(0, Ordering::Relaxed);
    SKIP.store(skip, Ordering::Relaxed);
}
pub fn history_audit_seen() -> u64 { SEEN.load(Ordering::Relaxed) }
'''
    (work / 'tracked.rs').write_text(abi)
    (work / 'lib-before-audit.rs').write_bytes((src / 'lib.rs').read_bytes())
    with (src / 'lib.rs').open('a') as f:
        f.write('\n#[doc(hidden)]\npub use history::{history_audit_begin, history_audit_seen};\n')
