"""Negative control for the scratch adapter. No changes to the Rust tests."""
import os
from pathlib import Path
import re
import subprocess

TRACE = r'''
#[cfg(debug_assertions)]
pub fn record(name: &str) -> bool {
    use std::io::Write;
    // File-host tests can start subprocesses sharing the same stderr pipe.
    // A Rust lock is process-local. Submit one line in a single pipe write
    // within POSIX PIPE_BUF, without affecting container_cost allocations.
    let mut line = [0u8; 512];
    let mut rest = line.as_mut_slice();
    writeln!(rest, "K_CALL\t{}\t{}", name,
        std::thread::current().name().unwrap_or("")).unwrap();
    let unused = rest.len();
    std::io::stderr().lock().write_all(&line[..line.len()-unused]).unwrap();
    if std::env::var("COL_SKIP").as_deref() == Ok(name) {
        writeln!(std::io::stderr(), "skipped K {}", name).unwrap();
        true
    } else { false }
}
'''


def instrument(root):
    exports = set()
    for module in ('lib','writes','spans'):
        path=root/'store/col-boundary'/(module+'.rs')
        pattern = r'pub fn (col_\w+|ca_validate_schema|r#\w+)\(.*?\) -> Result<.*?> \{'
        def inject(m):
            name=m[1].replace('r#',module+'_')
            exports.add(name)
            error = 'LaserError::ContractViolation' if module=='lib' else 'Error::Refused'
            return m[0]+'''
        #[cfg(debug_assertions)]
        {
            static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
            if *SKIP.get_or_init(|| crate::record("'''+name+'''")) {
                return Err('''+error+''');
            }
        }'''
        text=re.sub(pattern,inject,path.read_text())
        path.write_text(text+(TRACE if module=='lib' else ''))
    base=root/'store/col-boundary'
    (base/'entries.rs').write_text(Path('oracle/entries.rs').read_text())
    with (base/'lib.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod entries;\n')
    return exports


def verify(root, exports):
    hits={}
    for stem,package in [('integrated','collection'), ('dependent','collection-host'),
                         ('collection','file-host'), ('native_collection','file-host'),
                         ('collection_probe','file-host'), ('cli','file-host'), ('confirm','collection'), ('entries','col-boundary')]:
        binary=Path(os.environ['CARGO_TARGET_DIR'])/'debug/examples/collection-probe'
        cwd=root if stem=='cli' else root/'store'/package
        for line in (root.parent/(stem+'.log')).read_text().splitlines():
            m=re.match(r' +Running .*?\((.*)\)$',line)
            if m:
                binary=Path(m[1])
                if not binary.is_absolute(): binary=root/binary
            if line.startswith('K_CALL\t'):
                _,name,case=line.split('\t')
                hits.setdefault(name,[]).append((binary,cwd,case))
    assert hits and hits.keys()<=exports
    report={}
    for name, witnesses in sorted(hits.items()):
        for binary,cwd,case in sorted(witnesses,key=lambda x:(x[2].startswith('entries::'),x[2].startswith('confirm_only_'),not x[2],len(x[2]),x[2])):
            if Path(binary).name=='collection-probe':
                args=['--help']
            elif case and case!='main':
                args=['--exact',case]
            else:
                continue
            proc=subprocess.run([binary,*args],cwd=cwd,env=dict(os.environ,COL_SKIP=name),
                                text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=180)
            if proc.returncode and 'skipped K '+name+'\n' in proc.stdout:
                report[name]=case
                break
        else:
            raise AssertionError((name,witnesses))
    missed=sorted(exports-hits.keys())
    print(len(report),'K early returns detected. Unobserved:',*missed,flush=True)
    assert not missed,missed
    return dict(rejected=len(report),witnesses=report,unobserved=missed,
                supplementary=sorted(k for k,v in report.items() if v.startswith(('entries::','confirm_only_'))))
