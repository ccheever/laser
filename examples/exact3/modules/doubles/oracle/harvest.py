from pathlib import Path
import re
def harvest(crate, examples):
    (examples/'packing.rs').write_bytes(Path("oracle/adapter/packing.rs").read_bytes())
    s=(crate/'src/tests.rs').read_text()
    names=re.findall(r'#\[test\]\s*fn (\w+)',s)
    s=s.replace('#[test]\nfn ', 'fn ').replace('fn sample_schema','pub fn sample_schema')
    s=s.replace('host.snapshot(&door).canonical_state_key()', 'crate::snapshot(host.snapshot(&door))')
    s=s.replace('compare_door_traces(', 'crate::traces(')
    s=s.replace('let web_js = l0.emit_web_l0_module();','let web_js = l0.emit_web_l0_module(); crate::web(&web_js);')
    s=s.replace('let fired = host.advance_clock','crate::wakes(&host.pending_wakes, 30); let fired = host.advance_clock')
    s=s.replace('assert_eq!(host.durable_emitted.len(), emitted_before_replay);','''assert_eq!(host.durable_emitted.len(), emitted_before_replay);
    crate::snapshot(host.snapshot(&door));
    crate::replayed(host.durable_emitted.len()==emitted_before_replay);''')
    s=s.replace('verify_reducer_purity(', 'crate::purity(')
    (examples/'cases.rs').write_text(s+'\npub fn run(){'+''.join(n+'();' for n in names)+'}')
