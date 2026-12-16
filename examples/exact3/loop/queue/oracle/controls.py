"""Only the disposable bindings see these negative controls."""
from pathlib import Path
import re, os, subprocess

def instrument(dest, base):
    original=(base/'abi/queue.rs').read_text()
    injected=r'''
    {
        use std::io::Write;
        let key="KEY";
        let root=std::path::Path::new(env!("QUEUE_BUILD"));
        let case=std::thread::current().name().unwrap_or("main").to_owned();
        let mut log=std::fs::OpenOptions::new().create(true).append(true).open(root.join("entered")).unwrap();
        log.write_all(format!("{case} {key}\n").as_bytes()).unwrap();
        if std::fs::read_to_string(root.join("bypass")).as_deref().ok()==Some(key){
            std::fs::write(root.join("skipped"),key).unwrap();
            return Err(LaserError::ContractViolation);
        }
    }
'''
    pattern=r'^pub fn (lo_queue_\w+)\([^\n]+\{\s*$'
    wrapped=re.sub(pattern,lambda m:m[0]+injected.replace('KEY',m[1]),original,flags=re.M)
    (dest/'src/queue_bindings.rs').write_text(wrapped)
    assert wrapped!=original
    (base/'entered').write_text('')
    (base/'bypass').write_text('')

def controls(work,root):
    base=work/'build'
    dest=work/'adapter'
    used=set(re.findall(r'k::(lo_queue_\w+)\(',''.join(f.read_text() for f in (root/'oracle/adapter').glob('*.rs'))))
    entries={}
    for line in (base/'entered').read_text().splitlines():
        case,key=line.rsplit(' ',1)
        if case.startswith('queue::'):entries.setdefault(key,case)
    def binary(key):
        line=re.search(r'Running .* \((.*)\)',(work/f'adapter-{key}.log').read_text()).group(1)
        return dest/line
    extra='queue_return_controls::concurrent_union'
    key='lo_queue_timing_conflict'
    start=(base/'entered').stat().st_size
    subprocess.run([binary('lib'),'--exact',extra],cwd=dest/'loop',check=True)
    with (base/'entered').open() as log:
        log.seek(start)
        assert (extra+' '+key) in log.read().splitlines()
    entries.setdefault(key,extra)
    seen={}
    try:
        for key in sorted(used):
            case=entries.get(key,'preview::queue_reports_schema_with_ownership_and_union_refusals')
            cmd=[binary('lib' if key in entries else 'cli'),'--exact',case]
            (base/'bypass').write_text(key)
            (base/'skipped').write_text('')
            p=subprocess.run(cmd,cwd=dest/'loop',stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            assert p.returncode!=0 and ' ... FAILED' in p.stdout and (base/'skipped').read_text()==key,(key,case,p.stdout[-750:])
            seen[key]=case
    finally:
        (base/'bypass').write_text('')
    return seen
