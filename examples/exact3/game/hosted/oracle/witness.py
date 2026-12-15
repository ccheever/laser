"""Prove real runtime calls, then interrupt each adapter-to-K edge in turn."""
import os
import re
import subprocess
from pathlib import Path

MARKERS = r'''
fn record_call(name: &str) {
    use std::io::Write;
    if let Some(path) = std::env::var_os("HOSTED_CALLS") {
        let line = format!("{} {} {}\n", std::env::current_exe().unwrap().display(),
                           name, std::thread::current().name().unwrap_or_default());
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        f.write_all(line.as_bytes()).unwrap();
    }
}
'''


def instrument(path):
    text = path.read_text()
    pattern = r'^(    let st = unsafe \{ laser_(hw_\w+)\(.*)$'
    def add(m):
        name = m[2]
        return (f'    if std::env::var("HOSTED_SKIP").as_deref() == Ok("{name}") {{\n'
                f'        eprintln!("skipped {name}");\n'
                '        return Err(LaserError::ContractViolation);\n    }\n'
                + m[1] + f'\n    super::record_call("{name}");')
    text, n = re.subn(pattern, add, text, flags=re.M)
    assert n and n == len(re.findall('^pub fn hw_', text, re.M))
    path.write_text(text + MARKERS)


def control(game, work, run):
    # The original integration run has already finished. Only this disposable
    # copy gains instrumentation after each generated foreign call.
    src = game/'hosted/src'
    edges = set()
    for path in Path('oracle/adapter').glob('*.rs'):
        edges.update(re.findall(r'\b(hw_\w+)\(', path.read_text()))
    bindings = set(re.findall(r'^pub fn (hw_\w+)\(', (src/'k.rs').read_text(), re.M))
    assert bindings and edges == bindings, (bindings-edges, edges-bindings)
    instrument(src/'k.rs')
    calls = work/'calls.txt'
    calls.write_text('')
    # Replay the checked-in answers in the test executable itself. These
    # reach the custom-record and haptic APIs absent from the five suites.
    probe = Path('oracle/answers.rs').read_text()
    probe = probe.replace('fn main() {', '#[test] fn boundary_answers() {\n    let mut lines = Vec::new();')
    probe = probe.replace('println!(', 'emit!(')
    probe = probe.replace('let mut lines = Vec::new();', '''let mut lines = Vec::new();
    macro_rules! emit { ($($arg:tt)*) => { lines.push(format!($($arg)*)) } }''')
    probe = probe[:probe.rindex('}')] + r'''    assert_eq!(lines.join("\n") + "\n", include_str!("answers.txt"));
}
'''
    (game/'hosted/tests/probe.rs').write_text(probe)
    (game/'hosted/tests/answers.txt').write_bytes(Path('oracle/answers.txt').read_bytes())
    os.environ['HOSTED_CALLS'] = str(calls)
    try:
        args = ['cargo', 'test', '--offline', '--locked', '-p', 'exact-game-hosted',
                '--features', 'dev-observer', '--tests', '--', '--test-threads=1']
        run(*args, cwd=game, log='witness.log')
    finally:
        del os.environ['HOSTED_CALLS']
    observed = {}
    for line in calls.read_text().splitlines():
        exe, name, case = line.rsplit(' ', 2)
        if case and name in edges:
            observed.setdefault(name, (exe, case))
    missing = edges - observed.keys()
    print('Adapter calls seen:', len(observed), 'missing:', sorted(missing), flush=True)
    assert not missing, sorted(missing)
    refused = {}
    for name, (exe, case) in sorted(observed.items()):
        p = subprocess.run([exe, '--exact', case, '--nocapture'], cwd=game/'hosted',
                           env=dict(os.environ, HOSTED_SKIP=name), timeout=60,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        (work/(name+'.skip')).write_text(p.stdout)
        if not p.returncode or 'skipped '+name not in p.stdout or 'FAILED' not in p.stdout:
            raise RuntimeError((name, case, p.stdout[-600:]))
        refused[name] = case
    return dict(command=' '.join(args), observed=len(observed), refused=len(refused),
                negative='HOSTED_SKIP=<entry> <test binary> --exact <case> --nocapture',
                cases=refused)
