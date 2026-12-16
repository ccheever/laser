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

def answer(m):
    # The second fault: K succeeds, then every value it returns or writes
    # is changed before the adapter sees it. An adapter that calls K and
    # answers from Rust passes the early-return probe but not this one.
    name, params, body = m[1], m[2], m[4]
    outs = re.findall(r'(\w+): &mut \[', params)
    hook = '    if audio_answer("' + name + '") {\n'
    if 'Ok(out_ret)' in body:
        hook += '        Perturb::perturb(&mut out_ret);\n'
    for x in outs:
        hook += '        for v in ' + x + '.iter_mut() { Perturb::perturb(v); }\n'
    hook += '    }\n'
    # The generated status binding is also named st; a slice of that name
    # would be shadowed, so the status is renamed first.
    body = m[0]
    if 'st' in outs:
        body = body.replace('let st = unsafe {', 'let laser_status = unsafe {')
        body = body.replace('LaserError::from_status(st)?', 'LaserError::from_status(laser_status)?')
        assert 'laser_status = unsafe' in body and 'from_status(laser_status)' in body, name
    tail = '    Ok(out_ret)\n}' if 'Ok(out_ret)' in body else '    Ok(())\n}'
    assert body.endswith(tail), name
    return body[:-len(tail)] + hook + tail

def guard(rel, text, entries):
    """Insert an entry guard at the start of each function body."""
    res, pos = [], 0
    for m in re.finditer(r'\bfn\s+(\w+)\b', text):
        if m.start() < pos or text[max(0, m.start()-6):m.start()] == 'const ':
            continue
        if '//' in text[text.rfind('\n', 0, m.start())+1:m.start()]:
            continue
        depth, j = 0, m.end()
        while j < len(text):
            c = text[j]
            if c in '([<':
                depth += 1
            elif c in ')]>' and not (c == '>' and text[j-1] == '-'):
                depth -= 1
            elif depth == 0 and c in '{;':
                break
            j += 1
        if j >= len(text) or text[j] == ';':
            continue
        line = text.count('\n', 0, m.start()) + 1
        name = f'{rel}:{line}:{m[1]}'
        entries.append(name)
        res.append(text[pos:j+1])
        res.append(f' let _audio_entry = ::audio_ffi::audio_entry("{name}");')
        pos = j + 1
    res.append(text[pos:])
    return ''.join(res)

if sys.argv[1] == 'build':
    # Append inside the FFI module where the generated functions live.
    helper = r"""
fn audio_skip(name: &'static str) -> bool {
    use std::io::Write;
    std::thread_local! {
        static SEEN: std::cell::RefCell<std::collections::HashSet<&'static str>> = Default::default();
        static SKIP: String = std::env::var("AUDIO_BYPASS").unwrap_or_default();
    }
    let skip = SKIP.with(|s| s == name);
    let mut fresh: Vec<&'static str> = Vec::new();
    if SEEN.with(|seen| seen.borrow_mut().insert(name)) {
        fresh.push(name);
    }
    // Every overlay function on the stack of this K call is an adapter
    // entry of the call, logged once per test with an @ before its name.
    ENTRY_STACK.with(|stack| for e in stack.borrow().iter() {
        if SEEN.with(|seen| seen.borrow_mut().insert(e)) {
            fresh.push(e);
        }
    });
    if !fresh.is_empty() {
        let mut log = std::fs::OpenOptions::new().append(true).create(true)
            .open(std::env::var_os("AUDIO_CALLS").unwrap()).unwrap();
        let case = std::thread::current().name().unwrap_or("unknown").to_string();
        for x in fresh {
            let at = if x.starts_with("ga_") { "" } else { "@" };
            writeln!(log, "{}{} {}", at, x, case).unwrap();
        }
    }
    skip
}
std::thread_local! {
    static ENTRY_STACK: std::cell::RefCell<Vec<&'static str>> = Default::default();
    static ENTRY: String = std::env::var("AUDIO_ENTRY").unwrap_or_default();
}
/// Held by each function of the instrumented overlay copy.
pub struct AudioEntry(());
pub fn audio_entry(name: &'static str) -> AudioEntry {
    ENTRY_STACK.with(|stack| stack.borrow_mut().push(name));
    AudioEntry(())
}
impl Drop for AudioEntry {
    fn drop(&mut self) {
        ENTRY_STACK.with(|stack| { stack.borrow_mut().pop(); });
    }
}
fn audio_answer(name: &'static str) -> bool {
    std::thread_local! {
        static ANSWER: String = std::env::var("AUDIO_ANSWER").unwrap_or_default();
    }
    // The third fault: every K answer under one overlay function.
    let under = ENTRY.with(|e| !e.is_empty() && ENTRY_STACK.with(|stack| stack.borrow().iter().any(|x| x == e)));
    under || ANSWER.with(|s| s == name)
}
fn audio_down() -> bool {
    std::thread_local! {
        static DOWN: bool = std::env::var("AUDIO_ANSWER_MODE").is_ok_and(|m| m == "down");
    }
    DOWN.with(|d| *d)
}
trait Perturb { fn perturb(&mut self); }
// Integers flip their low bit, or in the second mode step down by one,
// so that a size K requests becomes too small rather than larger.
macro_rules! flip { ($($t:ty),*) => {$(impl Perturb for $t { fn perturb(&mut self) {
    if audio_down() { *self = self.wrapping_sub(1) } else { *self ^= 1 } } })*}; }
flip!(u8, u16, u32, u64, i8, i16, i32, i64, usize);
impl Perturb for bool { fn perturb(&mut self) { *self = !*self; } }
impl Perturb for f32 { fn perturb(&mut self) { *self = f32::from_bits(self.to_bits() ^ 0x4000_0000); } }
impl Perturb for f64 { fn perturb(&mut self) { *self = f64::from_bits(self.to_bits() ^ 0x4000_0000_0000_0000); } }
"""
    for record, fields in re.findall(r'pub struct (\w+) \{\n((?:    pub \w+: \w+,\n)+)\}', source):
        members = re.findall(r'pub (\w+):', fields)
        helper += 'impl Perturb for ' + record + ' { fn perturb(&mut self) { ' + ' '.join(
            f'Perturb::perturb(&mut self.{f});' for f in members) + ' } }\n'
    code = re.sub(r'^pub fn (ga_\w+)\((.*)\) -> Result<(.*)> \{\n((?:.*\n)*?)\}', answer, source, flags=re.M)
    assert code.count('audio_answer("') == len(names), 'every entry gets an answer fault'
    code = re.sub(pattern, instrument, code, flags=re.M)
    code = code.replace('pub mod ffi {', 'pub mod ffi {' + helper, 1)
    Path(os.environ['K_BINDINGS']).write_text(code)
    # A copy of the overlay crate in which every function holds an entry
    # guard. Tests and const functions are left as they are.
    import shutil
    shutil.rmtree(out/'src', ignore_errors=True)
    shutil.copytree(root/'overlay/game/audio/src', out/'src')
    entries = []
    for path in sorted((out/'src').rglob('*.rs')):
        rel = path.relative_to(out/'src').as_posix()
        if rel.endswith('/tests.rs'):
            continue
        text = path.read_text()
        cut = text.find('#[cfg(test)]')
        head, tail = (text, '') if cut < 0 else (text[:cut], text[cut:])
        path.write_text(guard(rel, head, entries) + tail)
    (out/'entries').write_text(''.join(e+'\n' for e in entries))
    (out/'count').write_text(str(len(names)))
    (out/'required').write_text(''.join(x+'\n' for x in sorted(required)))
    sys.exit(0)

witnesses = {name: [] for name in required}
entry_witnesses = {}
def run(binary, args, skip='', answer='', mode='', entry=''):
    trace = out/'calls'
    trace.write_text('')
    p = subprocess.run([out/binary, *args], env=dict(os.environ, AUDIO_CALLS=str(trace),
                       AUDIO_BYPASS=skip, AUDIO_ANSWER=answer, AUDIO_ANSWER_MODE=mode, AUDIO_ENTRY=entry), stdout=subprocess.PIPE,
                       stderr=subprocess.STDOUT, timeout=600)
    calls = [line.split(' ', 1) for line in trace.read_text().splitlines()]
    return p, calls

for binary in sys.argv[2:]:
    p, calls = run(binary, ['--test-threads=1'])
    (out/(binary+'.normal')).write_bytes(p.stdout)
    if p.returncode or b'test result: ok.' not in p.stdout:
        raise RuntimeError((binary, p.stdout[-1200:]))
    for name, case in calls:
        if name.startswith('@'):
            entry_witnesses.setdefault(name[1:], [])
            if (binary, case) not in entry_witnesses[name[1:]]:
                entry_witnesses[name[1:]].append((binary, case))
            continue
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

# A changed K answer must change a public result: some witness of each
# entry fails when every value K returns or writes for it is perturbed.
# The flip mode is tried first. A size answer made larger by one is
# harmless storage, so the second mode steps integers down by one.
ignored = []
with (out/'answers').open('w') as answers:
    for name in sorted(required):
        def refused():
            for mode in ('flip', 'down'):
                for binary, case in witnesses[name]:
                    p, calls = run(binary, ['--exact', case, '--test-threads=1'], answer=name, mode=mode)
                    if p.returncode == 101 and [name, case] in calls and b'test result: FAILED' in p.stdout:
                        (out/(name+'.answer')).write_bytes(p.stdout)
                        print(name, mode, binary, case, file=answers, flush=True)
                        return True
            return False
        if not refused():
            ignored.append(name)
if ignored:
    raise RuntimeError(f'Adapter answers that ignore K {ignored}')
print('Individual adapter answers refused', len(required), 'of', len(required))

# R9 for each adapter entry: every function of the overlay that is on the
# stack of a K call is an entry. Perturbing every K answer beneath it must
# fail a witness, so an entry that calls K and returns Rust's answer is
# named. At most WITNESSES witnesses are tried in each mode.
WITNESSES = 12
listed = set((out/'entries').read_text().split())
assert set(entry_witnesses) <= listed, sorted(set(entry_witnesses) - listed)[:5]
ignored = []
with (out/'entry-answers').open('w') as log:
    for name in sorted(entry_witnesses):
        def refused():
            for mode in ('flip', 'down'):
                for binary, case in entry_witnesses[name][:WITNESSES]:
                    p, calls = run(binary, ['--exact', case, '--test-threads=1'], mode=mode, entry=name)
                    if p.returncode == 101 and b'test result: FAILED' in p.stdout:
                        print(name, mode, binary, case, file=log, flush=True)
                        return True
            return False
        if not refused():
            ignored.append(name)
if ignored:
    raise RuntimeError(f'Adapter entries that ignore K {ignored}')
print('Adapter entries refused', len(entry_witnesses), 'of', len(entry_witnesses), 'reaching K, of', len(listed), 'functions')
