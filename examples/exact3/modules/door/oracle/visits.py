"""Measure runtime crossings in an extra build after the uninstrumented comparison."""
import re

# The reference has inherent impl blocks, including generic stream impls.
def methods(code):
    for match in re.finditer(r'(?m)^impl(?:<.*?>)? (\w+)|^    pub (?:const )?fn (\w+)',code):
        if match[1]:
            owner = match[1]
        else:
            yield owner+'.'+match[2], code.index('{',match.end())+1

def install(rust, src):
    expected = {key for f in (rust/'modules/door/src').glob('*.rs')
                if 'test' not in f.name for key,_ in methods(f.read_text())}
    seen = set()
    for path in src.glob('*.rs'):
        if path.stem in ('native','dependency','rows','tests','bytes_tests'):
            continue
        code = path.read_text()
        for key,pos in reversed(list(methods(code))):
            if key not in expected:
                continue
            assert key not in seen, key
            seen.add(key)
            code = code[:pos]+f'\n        let _visit = crate::Visit::new("{key}");'+code[pos:]
        path.write_text(code)
    assert seen == expected, expected-seen
    # Register actual returns from the generated FFI wrappers. Nested
    # Rust methods share a thread-local counter, so concurrent tests
    # cannot give one another credit for a K call.
    for name in ('native','dependency'):
        path = src/(name+'.rs')
        code = path.read_text().replace('LaserError::from_status(st)?;',
            'LaserError::from_status(st)?; crate::crossed();')
        code=re.sub(r'(?m)^( *pub fn [^\n]+ -> Result<(?:bool|[ui]\d+), (?:LaserError|Error)> \{)$',
                    r'\1\n        if crate::skip() { return Ok(Default::default()); }',code)
        if name=='native':
            hook = '        Ok(value)\n'
            assert hook in code
            code = code.replace(hook,'        crate::crossed();\n'+hook)
        path.write_text(code)
    with (src/'lib.rs').open('a') as f:
        f.write('''
thread_local! { static RETURNS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }
fn crossed() { RETURNS.with(|n| n.set(n.get()+1)); }
thread_local! {
    static SKIPPING:std::cell::Cell<bool>=const {std::cell::Cell::new(false)};
    static TARGET:String=std::env::var("DOOR_SKIP").unwrap_or_default();
}
fn skip()->bool{
    let active=SKIPPING.with(|b|b.get());
    if active {eprintln!("@door-skip");}
    active
}
struct Visit(&'static str, u64, bool);
impl Visit {
    fn new(name: &'static str) -> Self {
        let prior=SKIPPING.with(|b|b.replace(b.get()||TARGET.with(|t|t==name)));
        Visit(name, RETURNS.with(|n| n.get()),prior)
    }
}
impl Drop for Visit {
    fn drop(&mut self) {
        SKIPPING.with(|b|b.set(self.2));
        if self.1 != RETURNS.with(|n| n.get()) { eprintln!("@door-hit {}",self.0); }
    }
}
''')
    return expected

def controls(expected, target, comparisons, tree):
    """Skip generated wrappers under one public method per process."""
    import os, subprocess
    rejected={}
    for key in sorted(expected):
        for example,reference in comparisons.items():
            run=subprocess.run([target/'debug/examples'/example],cwd=tree,
                env={**os.environ,'DOOR_SKIP':key},capture_output=True,timeout=15)
            if run.returncode or run.stdout!=reference.encode():
                assert b'@door-skip' in run.stderr, (key,run.stderr[-480:])
                rejected[key]=example
                break
    return rejected
