"""Differential and negative controls in the scratch Rust workspace."""
import json, os, re, shutil
from pathlib import Path

def append(src, file, probe):
    with (src/file).open('a') as stream:
        stream.write('\n'+Path('oracle/'+probe+'.rs').read_text())

def edge_cases(run,work,src):
    append(src,'lib.rs','audit')
    append(src,'lib.rs','second')
    append(src,'members/sweeps.rs','local')
    log=run('cargo','test','--offline','--locked','-p','exact-core-data','--lib',
            'cd_audit_','--','--nocapture','--test-threads=1',cwd=work)
    rows=sorted(re.findall(r'EDGE [^\n]+',log))
    expected=Path('oracle/audit.txt').read_text().splitlines()
    assert rows==expected and rows, (set(rows)-set(expected),set(expected)-set(rows))
    return len(rows)

def original_checks(run,work,crate,reference,scratch):
    src=crate/'src'
    try:
        append(src,'lib.rs','charges_probe')
        run('cargo','test','--offline','--locked','-p','exact-core-data','--lib','cd_trace_charge_clone',cwd=work)
        edges=edge_cases(run,work,src)
        shutil.copytree(reference/'src',src,dirs_exist_ok=True)
        os.environ["CD_LIBDIR"]=str(scratch)
        run("rustc","--edition=2021","--crate-type=rlib","--crate-name=cd_bridge",
            Path("oracle/adapter/bridge.rs").resolve(),"-O","-L",scratch,"-lstatic=cd","-lstatic=owner",
            "-o",scratch/"libcd_bridge.rlib",cwd=work)
        (crate/"build.rs").write_text('fn main(){println!("cargo:rustc-link-search=all={}",env!("CD_LIBDIR"));}\n')
        append(src,'lib.rs','adapter/tables')
        append(src,'lib.rs','adapter/project')
        append(src,'lib.rs','generated')
        append(src,'pages/projection/tests.rs','generated_pages')
        log=run('cargo','test','--offline','--locked','--release','-p','exact-core-data',
                '--lib','cd_generated_','--','--nocapture','--test-threads=1',cwd=work)
        stats={k:dict(inputs=int(total),accepted=int(ok)) for k,total,ok in
               re.findall(r'GENERATED (\w+) (\d+) (\d+)',log)}
        assert set(stats)==set('object validate surface activities modules conforms image validator extract policy derive landing finite arguments collect literal selector delivery'.split()),stats
        assert all(r['inputs']>=1_000_000 and 0<r['accepted']<r['inputs'] for r in stats.values())
        return dict(generated=stats,audit_edges=edges)
    finally:
        (crate/'build.rs').unlink(missing_ok=True)
        shutil.copytree(reference/'src',src,dirs_exist_ok=True)

def instrument(program,owner=False):
    # Inject just before entering each generated wrapper. Select one at
    # a time without recompiling or changing any original test.
    def trace(m):
        name=('owner_' if owner else '')+m[2]
        err='Error::Refused' if owner else 'LaserError::ContractViolation'
        return (m[1]+f' if std::env::var("CD_SKIP_ENTRY").as_deref()==Ok("{name}") {{'
                f'eprintln!("CD_SKIPPED {name}"); return Err({err}); }}'
                f' eprintln!("CD_ENTER {name}");')
    pattern=r'(pub fn r#(\w+)\([^\n]+\{)' if owner else r'(pub fn (cd_\w+)\([^\n]+\{)'
    return re.sub(pattern,trace,program)

def test_executable(run,work,package):
    log=run('cargo','test','--offline','--locked','--no-run','--lib','-p',package,
            '--message-format=json',cwd=work)
    paths=[]
    for line in log.splitlines():
        if not line.startswith('{'):continue
        msg=json.loads(line)
        if msg.get('executable') and msg['target']['name']==package.replace('-','_'):
            paths.append(msg['executable'])
    [path]=paths
    return path

def forbid_skips(run,names,command,killed):
    for name in sorted(set(names)-set(killed)):
        result=run('env','CD_SKIP_ENTRY='+name,*command,reject=True)
        assert 'CD_SKIPPED '+name in result and 'CD_ENTER '+name not in result,(name,result[-500:])
        killed.append(name)
