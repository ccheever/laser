"""Suppress each K binding in each direction exercised by the integration probe."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys

entries = """
entity_words roll_key_words_u64 name_words clock_draw
lz_candidate delivery_loan section_append cue_kind_named delivery_start_tick
message_read cue_read outbox_new outbox_snapshot outbox_message outbox_cue
outbox_confirmed outbox_take outbox_discard delivery_list outbox_equal
delivery_open outbox_open delivery_plan delivery_row
""".split()
directions = {
    'delivery_loan': [('compress', '!decode'), ('decompress', 'decode && !retry'),
                      ('retry', 'decode && retry')],
    'section_append': [('compress', '!decode'), ('decompress', 'decode')],
    'delivery_open': [('message', '!cue'), ('cue', 'cue')],
    'delivery_row': [('message', '!cue'), ('cue', 'cue')],
}


fields = '''bool u8 u16 u32 u64 i8 i16 i32 i64 f32 f64 take length count
            bytes text section finish seq str progress'''.split()
for binding in ('message_read', 'cue_read'):
    directions[binding] = [(name, f'op == {i}') for i, name in enumerate(fields)]


def faults(entry):
    for mode, condition in directions.get(entry, [('', 'true')]):
        yield 'gc_' + entry + (':' + mode if mode else ''), condition


def instrument(out):
    text = (out / 'abi/gc.rs').read_text()
    for entry in entries:
        pattern = rf'(pub fn gc_{entry}\(.*\) -> Result<.*> \{{\n)'
        # Cache only the selected fault. A process can encode before decoding.
        fault = ''
        for i, (name, guard) in enumerate(faults(entry)):
            fault += f"""
    static SKIP{i}: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if ({guard}) && *SKIP{i}.get_or_init(|| std::env::var("GC_SKIP").as_deref() == Ok("{name}")) {{
        eprintln!("bypassed {name}");
        return Err(LaserError::Fail(931));
    }}
"""
        text, n = re.subn(pattern, lambda m: m[1] + fault, text)
        assert n == 1, entry
    (out / 'probed.rs').write_text(text)


def rejected(binary, name, *args):
    p = subprocess.run([binary, *args], env=dict(os.environ, GC_SKIP=name),
                       capture_output=True, text=True, timeout=45)
    if p.returncode == 0:
        return False
    if 'bypassed ' + name not in p.stderr.splitlines() or 'Fail(931)' not in p.stderr:
        raise SystemExit(f'{name}: unrelated probe failure {p.returncode} {p.stderr}')
    return True


def run(out, binary):
    names = [name for entry in entries for name, _ in faults(entry)]
    for name in names:
        if not rejected(binary, name):
            raise SystemExit(f'{name} bypass did not fail the probe')
    (out / 'skip.json').write_text(json.dumps(names))
    print(f'{len(names)} skipped K calls rejected')


if __name__ == '__main__':
    folder = Path(sys.argv[1])
    if len(sys.argv) == 2:
        instrument(folder)
    else:
        run(folder, sys.argv[2])
