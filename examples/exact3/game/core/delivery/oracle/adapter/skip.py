"""Run the public and private probes once per suppressed K binding."""
import json
from pathlib import Path
import re
import os
import subprocess
import sys

entries = """
entity_words roll_key_words_u64 name_words clock_draw
lz_candidate delivery_loan section_append cue_kind_named delivery_start_tick
message_value cue_value outbox_new outbox_snapshot outbox_message outbox_cue
outbox_confirmed outbox_take outbox_discard delivery_list outbox_equal
delivery_open outbox_open delivery_plan delivery_row
""".split()
names = ['gc_' + e for e in entries]
out = Path(sys.argv[1])
if len(sys.argv) == 2:
    text = (out / 'abi/gc.rs').read_text()
    for name in names:
        pattern = rf'(pub fn {name}\(.*\) -> Result<.*> \{{\n)'
        # Cache the decision per process so game tests pay no per-call getenv.
        fault = '''
    static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *SKIP.get_or_init(|| std::env::var("GC_SKIP").as_deref() == Ok("NAME")) {
        eprintln!("bypassed NAME");
        return Err(LaserError::Fail(931));
    }
'''.replace('NAME', name)
        text, n = re.subn(pattern, lambda m: m[1] + fault, text)
        assert n == 1, name
    (out / 'probed.rs').write_text(text)
else:
    binary = sys.argv[2]
    for name in names:
        p = subprocess.run([binary], env=dict(os.environ, GC_SKIP=name),
                           capture_output=True, text=True, timeout=45)
        if p.returncode == 0 or 'bypassed ' + name not in p.stderr or 'Fail(931)' not in p.stderr:
            raise SystemExit(f'{name} bypass did not fail the probe: {p.returncode} {p.stderr}')
    (out / 'skip.json').write_text(json.dumps(names))
    print(f'{len(names)} skipped K calls rejected')
