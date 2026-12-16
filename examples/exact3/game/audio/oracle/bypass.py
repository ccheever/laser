"""Find a live stock-test witness, then suppress one adapter entry at a time."""
import os
from pathlib import Path
import re
import subprocess
import sys

root = Path(os.environ['S'])
out = root/'bypass'
# These exports are K-to-K calls or standalone examples. They are never
# called through the Cargo adapter. Keep this list independent of the overlay.
standalone = set("""
ga_alloc_failure ga_audio_digest ga_audio_heard_digest ga_batch ga_bus_match ga_check
ga_finding ga_key_of ga_ledger_push ga_ledger_words ga_listener ga_pose
ga_publish ga_render ga_ring_new ga_ring_window ga_seed_point ga_synthesize
ga_tick_length
""".split())
source = (root/'abi/audio.rs').read_text()
pattern = r'^pub fn (ga_\w+)\(.*\) -> Result<.*> \{'
names = set(re.findall(pattern, source, re.M))
assert standalone <= names and len(names) == source.count('pub fn ga_')
required = names - standalone

def instrument(m):
    # Only in the second, instrumented copy. No counters or files in
    # the actual adapter or in the unmodified Cargo test runs.
    return m[0] + '''
    if audio_skip("''' + m[1] + '''") {
        return Err(LaserError::Fail(14891));
    }'''

if sys.argv[1] == 'build':
    # Append inside the FFI module where the generated functions live.
    helper = r'''
fn audio_skip(name: &'static str) -> bool {
    use std::io::Write;
    std::thread_local! {
        static SEEN: std::cell::RefCell<std::collections::HashSet<&'static str>> = Default::default();
        static SKIP: String = std::env::var("AUDIO_BYPASS").unwrap_or_default();
    }
    let skip = SKIP.with(|s| s == name);
    if !name.starts_with("answer:") && SEEN.with(|seen| seen.borrow_mut().insert(name)) {
        let mut log = std::fs::OpenOptions::new().append(true).create(true)
            .open(std::env::var_os("AUDIO_CALLS").unwrap()).unwrap();
        writeln!(log, "{} {}", name, std::thread::current().name().unwrap_or("unknown")).unwrap();
    }
    skip
}
'''
    code = re.sub(pattern, instrument, source, flags=re.M)
    i = code.index("    Ok(out_ret)",code.index("pub fn ga_ratio("))
    code = code[:i] + '    if audio_skip("answer:ga_ratio") { return Ok(-123.25); }\n' + code[i:]
    code = code.replace('pub mod ffi {', 'pub mod ffi {' + helper, 1)
    Path(os.environ['K_BINDINGS']).write_text(code)
    (out/'count').write_text(str(len(names)))
    (out/'required').write_text(''.join(x+'\n' for x in sorted(required)))
    sys.exit(0)

witnesses = {name: [] for name in required}
def run(binary, args, skip=''):
    trace = out/'calls'
    trace.write_text('')
    p = subprocess.run([out/binary, *args], env=dict(os.environ, AUDIO_CALLS=str(trace),
                       AUDIO_BYPASS=skip), stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                       timeout=120)
    calls = [line.split(' ', 1) for line in trace.read_text().splitlines()]
    return p, calls

for binary in sys.argv[2:]:
    p, calls = run(binary, ['--test-threads=1'])
    (out/(binary+'.normal')).write_bytes(p.stdout)
    if p.returncode or b'test result: ok.' not in p.stdout:
        raise RuntimeError((binary, p.stdout[-1200:]))
    for name, case in calls:
        if name not in required:
            raise RuntimeError(f'Unexpected adapter entry {name}')
        if (binary, case) not in witnesses[name]:
            witnesses[name].append((binary, case))
(out/'witnesses').write_text(''.join(f'{name} {witnesses[name]}\n' for name in sorted(required)))
missing = sorted(k for k, v in witnesses.items() if not v)
if missing:
    raise RuntimeError(f'Adapter skipped K calls {missing}')
failed = []
with (out/'rejected').open('w') as rejected:
    for name in sorted(required):
        for binary, case in witnesses[name]:
            p, calls = run(binary, ['--exact', case, '--test-threads=1'], name)
            # The real test passed in the baseline. Require a reached
            # early return and a failure caused by that specific error.
            if (p.returncode == 101 and [name, case] in calls and
                b'Fail(14891)' in p.stdout and b'test result: FAILED' in p.stdout):
                (out/(name+'.log')).write_bytes(p.stdout)
                print(name, binary, case, file=rejected, flush=True)
                break
        else:
            failed.append(name)
if failed:
    raise RuntimeError(f'Undetected ABI bypasses {failed}')
print('Individual adapter bypasses rejected', len(required), 'of', len(required))

# A successful, deliberately wrong K answer must reach each public result.
# A call followed by a Rust recomputation passes the early-return probe.
with (out/'answers').open('w') as answers:
    for case in ['gain_answer', 'pitch_answer']:
        p, calls = run('public', ['--exact', case, '--test-threads=1'], 'answer:ga_ratio')
        if not (p.returncode == 101 and ['ga_ratio', case] in calls and
                b'left: -123.25' in p.stdout and b'test result: FAILED' in p.stdout):
            raise RuntimeError(f'{case} discarded the K answer')
        print('ga_ratio',case,file=answers)
