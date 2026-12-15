"""Prove the post-call witness rejects a successful early return for every ABI entry."""
import re


def detect(work, run):
    bindings = (work/'webcensus.rs').read_text()
    names = []
    calls = []

    def instrument(match):
        start, name, args = match.groups()
        names.append(name)
        # Feed default scalars and empty buffers. Even a domain refusal
        # must invoke K and return through the status check.
        count = len(args.split(', '))
        calls.append('    let _ = '+name+'('+', '.join(['Default::default()']*count)+').unwrap();')
        return start+'\n    if super::skip() == "'+name+'" { return Ok(Default::default()); }'

    bindings = re.sub(r'(pub fn (web_\w+)\((.*?)\) -> Result<\w+, LaserError> \{)',instrument,bindings)
    assert names and len(names)==bindings.count('pub fn web_')
    bindings = bindings.replace('LaserError::from_status(st)?;', 'LaserError::from_status(st)?; super::called();')
    assert bindings.count('super::called();') == len(names)
    src = work/'bypass.rs'
    src.write_text(bindings+'''
static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
fn skip() -> String { std::env::args().nth(1).unwrap_or_default() }
fn called() { COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
fn main() {
'''+'\n'.join(calls)+'''
    assert_eq!(COUNT.load(std::sync::atomic::Ordering::Relaxed), '''+str(len(names))+''', "missing K call");
}
''')
    exe = work/'bypass'
    run('rustc','--edition=2021',src,'-L',work,'-lstatic=webcensus','-o',exe)
    run(exe)
    for name in names:
        output = run(exe,name,reject=True)
        assert 'missing K call' in output,name
    return names
