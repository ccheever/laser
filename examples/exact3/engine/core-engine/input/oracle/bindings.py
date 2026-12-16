"""Force each generated K binding in turn and require an engine test that reaches it to fail.

The controls come from the binding file itself, not from a list. Every
generated function with a body that returns a K result gets a hook. One
traced control run of each engine test binary records which tests reach
which binding. Each reached binding is then forced to return zero (false)
without calling K, and the reaching tests run again. A binding whose zero
answer no test notices is forced to one (true). A binding no test notices
either way is a survivor and fails the check. Bindings that no engine test
reaches are listed, so the evidence says which entries rung 3 cannot see.
"""
import json, os, re, subprocess
from pathlib import Path as P

SCALARS = {'()', 'bool', 'u8', 'u16', 'u32', 'u64', 'i8', 'i16', 'i32', 'i64', 'f32', 'f64'}
SIGNATURE = re.compile(r'^(\s*)pub fn (r#\w+|\w+)\((.*)\) -> Result<(.+), (\w+)> \{$')

SUPPORT = r'''
#[doc(hidden)]
pub mod ce_bypass {
    use std::collections::HashSet;
    use std::sync::{Mutex, OnceLock};
    pub trait Forced: Sized { fn forced(alt: bool) -> Self; }
    impl Forced for bool { fn forced(alt: bool) -> Self { alt } }
    impl Forced for () { fn forced(_: bool) -> Self {} }
    macro_rules! numbers { ($($t:ty),*) => { $(impl Forced for $t { fn forced(alt: bool) -> Self { alt as u8 as $t } })* } }
    numbers!(u8, u16, u32, u64, i8, i16, i32, i64, f32, f64);
    struct Config { trace: Option<String>, force: Option<String>, alt: bool, seen: Mutex<HashSet<(String, &'static str)>> }
    fn config() -> &'static Config {
        static C: OnceLock<Config> = OnceLock::new();
        C.get_or_init(|| Config {
            trace: std::env::var("CE_BINDING_TRACE").ok(),
            force: std::env::var("CE_BYPASS").ok(),
            alt: std::env::var_os("CE_BYPASS_ALT").is_some(),
            seen: Mutex::new(HashSet::new()),
        })
    }
    pub fn hit<T: Forced>(name: &'static str) -> Option<T> {
        let c = config();
        if let Some(path) = &c.trace {
            let test = std::thread::current().name().unwrap_or("?").to_owned();
            if c.seen.lock().unwrap().insert((test.clone(), name)) {
                use std::io::Write;
                // One write per line: concurrent test threads append to the same file.
                let line = format!("{test}\t{name}\n");
                let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
                f.write_all(line.as_bytes()).unwrap();
            }
        }
        (c.force.as_deref() == Some(name)).then(|| T::forced(c.alt))
    }
    /// A generated record holds only integer, float and bool fields. The
    /// first forced run returns its default, the second sets every byte to 1.
    pub fn record<T: Default>(name: &'static str) -> Option<T> {
        hit::<bool>(name).map(|alt| {
            let mut v = T::default();
            if alt {
                unsafe { core::ptr::write_bytes(&mut v as *mut T as *mut u8, 1, core::mem::size_of::<T>()) }
            }
            v
        })
    }
}
'''

def hooked(code):
    """Insert one hook per generated binding body. Return the text and the keys."""
    out, keys, stack, depth = [], [], [], 0
    for line in code.splitlines():
        m = re.match(r'^\s*pub mod (\w+) \{$', line)
        if m: stack.append((m[1], depth))
        out.append(line)
        s = SIGNATURE.match(line)
        # LaserError::from_status decodes a status word. It is not a K entry.
        if s and s[4] != 'Self' and s[2] != 'from_status':
            scope = [name for name, _ in stack if name != 'ffi']
            key = '::'.join(scope + [s[2].removeprefix('r#')])
            assert key not in keys, key
            keys.append(key)
            # Scalars are forced to zero and one; a record to its default and to all bytes 1.
            hook = 'hit' if s[4] in SCALARS else 'record'
            out.append(f'{s[1]}    if let Some(v) = crate::ce_bypass::{hook}("{key}") {{ return Ok(v); }}')
        depth += line.count('{') - line.count('}')
        while stack and depth <= stack[-1][1]:
            stack.pop()
    assert depth == 0 and not stack
    return '\n'.join(out) + '\n' + SUPPORT, keys

def outcome(binary, tests, env, timeout=600):
    binary, cwd = binary
    cmd = [binary, '--exact', *tests, '--test-threads=2'] if tests else [binary, '--test-threads=2']
    try:
        p = subprocess.run(cmd, cwd=cwd, env=env, timeout=timeout, text=True,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    except subprocess.TimeoutExpired:
        return 'timeout', []
    failed = re.findall(r'(?m)^test (\S+) \.\.\. FAILED$', p.stdout)
    if p.returncode and not failed:
        return 'aborted', []
    assert re.search(r'test result: (ok|FAILED)\.', p.stdout), p.stdout[-800:]
    return ('failed' if failed else 'passed'), failed

def exercise(tree, pkg, binaries, work, stage):
    """binaries maps a label to (test executable, package directory); each links the hooked binding file."""
    base = {k: v for k, v in os.environ.items() if k not in ('CE_BYPASS', 'CE_BYPASS_ALT', 'CE_BINDING_TRACE')}
    reach, control = {}, {}
    for label, binary in sorted(binaries.items()):
        trace = work / f'binding-trace-{label}.tsv'
        trace.unlink(missing_ok=True)
        state, failed = outcome(binary, [], dict(base, CE_BINDING_TRACE=str(trace)), timeout=3600)
        assert state in ('passed', 'failed'), (label, state)
        control[label] = failed
        print('control', label, state, failed, flush=True)
        for line in trace.read_text().splitlines() if trace.exists() else []:
            test, key = line.split('\t')
            reach.setdefault(key, {}).setdefault(label, set()).add(test)
    return reach, control

def force(reach, control, binaries, tree, pkg, keys):
    base = {k: v for k, v in os.environ.items() if k not in ('CE_BYPASS', 'CE_BYPASS_ALT', 'CE_BINDING_TRACE')}
    refused, survived = {}, []
    for key in sorted(reach):
        verdict = None
        for alt in (False, True):
            env = dict(base, CE_BYPASS=key, **({'CE_BYPASS_ALT': '1'} if alt else {}))
            for label in sorted(reach[key]):
                tests = sorted(reach[key][label] - set(control[label]))
                # A test thread without a name hides which test reached the binding: run them all.
                if '?' in tests or 'main' in tests: chunks = [[]]
                else: chunks = [tests[i:i + 8] for i in range(0, len(tests), 8)]
                for chunk in chunks:
                    state, failed = outcome(binaries[label], chunk, env)
                    if state != 'passed':
                        failed = [t for t in failed if t not in control[label]]
                        if state != 'failed' or failed:
                            verdict = dict(value=int(alt), binary=label, result=state, first=(failed or [None])[0])
                            break
                if verdict: break
            if verdict: break
        print('binding', key, verdict, flush=True)
        if verdict: refused[key] = verdict
        else: survived.append(key)
    return refused, survived

def run(tree, pkg, lib, build, work, stage, called=()):
    """lib is the generated binding file. build(flags) returns {label: executable} after building."""
    original = lib.read_text()
    code, keys = hooked(original)
    try:
        lib.write_text(code)
        binaries = build()
        reach, control = exercise(tree, pkg, binaries, work, stage)
        refused, survived = force(reach, control, binaries, tree, pkg, keys)
    finally:
        lib.write_text(original)
    unreached = sorted(set(keys) - set(reach))
    stage['bindings'] = dict(hooked=len(keys), reached=len(reach), refused=len(refused), survived=survived,
                             unreached=unreached, unreached_adapter_calls=[k for k in unreached if k in called],
                             control_failures=control, first_failure=refused)
    assert set(reach) <= set(keys), set(reach) - set(keys)
    assert not survived, survived
    return stage['bindings']
