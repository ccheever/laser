"""R9: the check fails when the adapter skips K.

Faults S1 to S7 skip K and dispatch.rs refuses them. Bypasses P1 and P2
enter K and then answer from Rust: dispatch.rs accepts them, and
oracle/poison.py, which changes each entry's K answer in turn, refuses them.

Each fault below replaces one adapter body in the scratch overlay with an
early return or with the Rust answer, rebuilds the overlay crate, and
requires dispatch.rs (every public method must enter its own K symbol) to
fail. The clean overlay is restored and rebuilt at the end.
"""
import json
import os
import re
import subprocess
from pathlib import Path

scratch = Path(os.environ['S'])
here = Path(__file__).resolve().parent
game = scratch / 'overlay/game'
src = game / 'asset/src'
env = dict(os.environ)
env.pop('GA_HITS', None)

ROW_INTO = re.compile(r'(    pub fn row_into\(&self, y: u32, above: Option<&\[u8\]>, dst: &mut \[u8\]\) -> Result<\(\), Refused> \{\n).*?\n    \}\n', re.S)
FAULTS = [
    ('S1', 'catalogue.rs', "    pub fn read(bytes: &'a [u8]) -> Result<Self, Refused> {\n        Self::open(bytes, 0)\n",
     "    pub fn read(bytes: &'a [u8]) -> Result<Self, Refused> {\n        let _ = bytes; Err(Refused::Short)\n"),
    ('S2', 'record.rs', '        k::ga_sound_empty(self.data).unwrap()\n', '        self.len() == 0\n'),
    ('S3', 'lib.rs', '        Texture(handle_id(path))\n', '        Texture(fnv1a(path.as_bytes()))\n'),
    ('S4', 'record.rs', ROW_INTO,
     r'\1        let _ = (above, dst); if y >= self.height { return Err(Refused::Length); } Err(Refused::Length)' + '\n    }\n'),
    ('S5', 'catalogue.rs', '        self.lookup(e, 2, frame.into())\n', '        let _ = (e, frame); None\n'),
    ('S6', 'record.rs', '        k::ga_samples(self.data, true).unwrap()\n', '        (self.data.len() as u32 - 16) / 2\n'),
    ('S7', 'facts.rs', '        self.get(p.0, SIZE)\n', '        let _ = p; [0, 0]\n'),
]


# Bypasses that enter K and then answer from Rust. dispatch.rs accepts
# them (each enters its K symbol); oracle/poison.py must refuse each.
BYPASSES = [
    ('P1', 'record.rs', 'SoundRecord::is_empty', '        k::ga_sound_empty(self.data).unwrap()\n',
     '        let _ = k::ga_sound_empty(self.data).unwrap();\n        self.data.len() == 16\n'),
    ('P2', 'record.rs', 'SoundRecord::frames', '        k::ga_samples(self.data, true).unwrap()\n',
     '        let _ = k::ga_samples(self.data, true).unwrap();\n        (self.data.len() as u32 - 16) / 2 / self.channels\n'),
]


def build():
    out = subprocess.run(['cargo', 'build', '--locked', '--offline', '-p', 'exact-game-asset'],
                         cwd=game, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if out.returncode:
        raise SystemExit('overlay build failed\n' + out.stdout[-4000:])
    subprocess.run(['rustc', '--edition=2021', str(here / 'adapter/dispatch.rs'), '@' + str(scratch / 'asset.args'),
                    '-L', str(scratch), '-o', str(scratch / 'dispatch')], env=env, check=True)


results = []
for name, rel, old, new in FAULTS:
    path = src / rel
    original = path.read_text()
    if isinstance(old, str):
        assert original.count(old) == 1, f'{name}: {old!r} occurs {original.count(old)} times in {rel}'
        patched = original.replace(old, new)
    else:
        patched, n = old.subn(new, original)
        assert n == 1, f'{name}: pattern occurs {n} times in {rel}'
    try:
        path.write_text(patched)
        build()
        run = subprocess.run([str(scratch / 'dispatch')], env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        if run.returncode == 0:
            raise SystemExit(f'skip fault {name} in {rel} was accepted by dispatch.rs')
        m = re.search(r'panicked at [^\n]*\n([^\n]*)', run.stderr)
        reason = m[1] if m else run.stderr.strip()[-200:]
        results.append({'fault': name, 'file': rel, 'refused': True, 'reason': reason})
        print(name, rel, 'refused:', reason)
    finally:
        path.write_text(original)
for name, rel, label, old, new in BYPASSES:
    path = src / rel
    original = path.read_text()
    assert original.count(old) == 1, f'{name}: {old!r} occurs {original.count(old)} times in {rel}'
    try:
        path.write_text(original.replace(old, new))
        build()
        subprocess.run([str(scratch / 'dispatch')], env=env, stdout=subprocess.DEVNULL, check=True)
        subprocess.run(['python3', str(here / 'poison.py'), name], env=env, stdout=subprocess.DEVNULL, check=True)
        same = json.loads((scratch / f'poison-{name}.json').read_text())['accepted']
        refused = any(e['label'] == label and e['reason'] is None for e in same)
        if not refused:
            raise SystemExit(f'bypass {name} in {rel} was accepted by oracle/poison.py')
        results.append({'fault': name, 'file': rel, 'refused': True,
                        'reason': f'oracle/poison.py: {label} unchanged when its K answer changes'})
        print(name, rel, 'refused by oracle/poison.py:', label)
    finally:
        path.write_text(original)
build()
clean = subprocess.run([str(scratch / 'dispatch')], env=env, stdout=subprocess.PIPE, text=True, check=True).stdout
assert clean == (scratch / 'dispatch.log').read_text(), 'restored overlay differs from the first dispatch run'
methods = int(re.search(r'dispatch_methods=(\d+)', clean)[1])
summary = {'methods_checked': methods, 'skip_total': len(FAULTS) + len(BYPASSES),
           'skip_refused': sum(r['refused'] for r in results), 'faults': results}
(scratch / 'dispatch.json').write_text(json.dumps(summary, indent=2) + '\n')
print(f"Dispatch verified: {methods} methods, {summary['skip_refused']}/{summary['skip_total']} skip faults refused")
