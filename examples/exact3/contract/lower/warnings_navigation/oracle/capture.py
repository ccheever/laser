"""Collect complete checked inputs, including the tests that build sources at run time."""
import json,os,re,shutil
from pathlib import Path
from join_wn import root
src=root/'oracle'

def capture(work,tree,flags,run):
    ref=work/'capture'
    lower=ref/'contract/lower'
    lower.parent.mkdir(exist_ok=True,parents=True)
    for directory,private in [('', 'contract'),('contract','lower')]:
        for original in (tree/directory).iterdir():
            path=ref/directory/original.name
            if original.name not in (private,'.git','target') and not path.is_symlink():
                path.symlink_to(original,target_is_directory=original.is_dir())
    shutil.copytree(tree/'contract/lower',lower,dirs_exist_ok=True)
    w=lower/'src/warnings'
    shutil.copy(src/'adapter/project.rs',w)
    f=lower/'src/warnings.rs'
    code=f.read_text()
    hook='    let controlled = roles::controlled(checked);'
    assert code.count(hook)==1
    # Each of these six original calls is made once on every checked root.
    # Integration checks the runtime trace for any additional dispatches.
    f.write_text(code.replace(hook,hook+'\n    for op in [3,6,7,8,9,10]{vectors::check_case(checked,op)}')+'\nmod project; mod vectors;\n')
    v=(src/'vectors.rs').read_text()
    body=v[:v.index('fn element(')]+v[v.index('fn check_case('):].replace('fn check_case','pub(super) fn check_case')
    body=body.replace('    println!(','''    use std::io::Write;
    let mut f=std::fs::OpenOptions::new().append(true).create(true)
        .open(std::env::var("WN_CAPTURE").unwrap()).unwrap();
    let line=format!(''').replace('        hex(&d)\n    );','        hex(&d)\n    );\n    writeln!(f,"{line}").unwrap();')
    (w/'vectors.rs').write_text(body)
    results=ref/'calls.tsv'
    results.unlink(missing_ok=True)
    os.environ.update(WN_CAPTURE=str(results),CARGO_MANIFEST_DIR=str(lower),RUST_TEST_THREADS='1')
    command=['rustc','--edition=2021','-Awarnings',*flags]
    crate=ref/'libnavigation_reference.rlib'
    run('capture-lib',*command,'--crate-name','navigation_reference','--crate-type=rlib','src/lib.rs','-o',crate,cwd=lower)
    command[command.index(next(s for s in flags if s.startswith('contract_lower=')))]='contract_lower='+str(crate)
    count=0
    for path in [Path('src/lib.rs'),*sorted(Path('tests')/p.name for p in (lower/'tests').glob('*.rs'))]:
        exe=ref/path.stem
        run('compile-'+path.stem,*command,'--test',path,'-o',exe,cwd=lower)
        log=run('run-'+path.stem,exe,cwd=lower)
        count+=int(re.search(r'test result: ok\. (\d+) passed',log)[1])
    lines=results.read_text().splitlines(True)
    raw=''.join(sorted(set(lines)))
    (ref/'unique.tsv').write_text(raw)
    print('stock tests',count,'calls',len(lines),'unique',len(set(lines)),flush=True)
    return raw,count,len(lines)
