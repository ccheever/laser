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
        else:
            code = instrument_predicate(code)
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


def instrument_predicate(code):
    """Observe the specific schema return and perturb only its answer byte."""
    start = code.index('pub fn ms_evaluate_response_predicate(')
    end = code.index('\n}', start)
    body = code[start:end]
    assert body.count('Ok(out_ret)') == 1 and 'LaserError::from_status(st)?;' in body
    hook = """if out_ret == 1 {
        let bit = dst[0];
        assert!(matches!(bit, b'0' | b'1'));
        eprintln!("@door-predicate {}", bit as char);
        if std::env::var("DOOR_FLIP_PREDICATE").unwrap_or_default().as_bytes() == [bit] {
            dst[0] ^= 1;
        }
    }
    Ok(out_ret)"""
    return code[:start] + body.replace('Ok(out_ret)', hook) + code[end:]


def predicate_controls(reference, target, tree):
    """A call elsewhere in resolve cannot stand in for the evaluator."""
    import os, subprocess
    expected = re.findall(r'^predicate ([01])$', reference, re.M)
    assert set(expected) == {'0', '1'}, reference
    results = {}
    for flip in ('', '0', '1'):
        run = subprocess.run([target/'debug/examples/ownership', '--predicate-probe'],
            cwd=tree, env={**os.environ, 'DOOR_FLIP_PREDICATE':flip},
            text=True, capture_output=True, timeout=15, check=True)
        seen = re.findall(r'^@door-predicate ([01])$', run.stderr, re.M)
        assert seen == expected, ('ms_evaluate_response_predicate returns', seen, expected)
        want = [str(1-int(b)) if b == flip else b for b in expected]
        assert run.stdout == ''.join('predicate '+b+'\n' for b in want), (flip,run.stdout,want)
        results['flip_'+flip if flip else 'normal'] = dict(
            evaluator_returns=len(seen), accepted=want.count('1'), refused=want.count('0'))
    return results
