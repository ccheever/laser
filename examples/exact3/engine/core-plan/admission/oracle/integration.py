"""Run the same unmodified Rust suites in the stock tree and a scratch-only overlay."""
import hashlib, os, re, shutil, subprocess
from pathlib import Path

def workspace(rust,work):
    dest=work/'adapted'
    if not dest.exists():
        def ignore(d,names):
            return {n for n in names if n in ('.git','node_modules','target') or (Path(d)/n).resolve()==work.parent}
        shutil.copytree(rust,dest,symlinks=True,ignore=ignore)
    return dest

def replace(text,begin,end,body):
    start=text.index(begin)
    stop=text.index(end,start+len(begin))
    return text[:start]+body+'\n'+text[stop:]

def install(rust,work):
    dest=workspace(rust,work)
    module=Path('engine/core-plan')
    src=rust/module
    out=dest/module
    original=(src/'build.rs').read_text()
    assert original.count('fn main() {')==1
    (out/'build.rs').write_text(original.replace('fn main() {','''fn main() {
    let abi=env!("CP_ADMISSION_ABI");
    println!("cargo:rustc-link-search=native={abi}");
    println!("cargo:rustc-link-lib=static=cpadm");
    println!("cargo:rerun-if-changed={abi}/libcpadm.a");
    println!("cargo:rerun-if-changed={abi}/admission.rs");
    std::fs::copy(format!("{abi}/admission.rs"),std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("admission_ffi.rs")).unwrap();'''))
    lib=(src/'src/lib.rs').read_text()
    lib+='\nmod admission_abi {include!(concat!(env!("OUT_DIR"),"/admission_ffi.rs"));}\n'
    (out/'src/lib.rs').write_text(lib)
    (out/'src/state/selection.rs').write_bytes(Path('oracle/adapter/selection.rs').read_bytes())
    return dest

def suites(rust,work,evidence,clean):
    dest=install(rust,work)
    outcomes=[]
    for name,tree,target in [('stock',rust,work.parent),('adapted',dest,work/'adapted-target')]:
        census=work/(name+'.tsv')
        census.unlink(missing_ok=True)
        cmd=['cargo','test','--locked','--offline','--no-fail-fast','-p','exact-core-plan','-p','exact-engine-origin']
        env=dict(os.environ,CARGO_TARGET_DIR=str(target),EXACT_CORE_PLAN_CENSUS_OUTPUT=str(census),CP_ADMISSION_ABI=str(work/'abi'))
        print(name,*cmd,flush=True)
        p=subprocess.run(cmd,cwd=tree,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (work/(name+'.log')).write_text(p.stdout)
        results=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',p.stdout)
        failures=re.findall(r'^test (\S+) \.\.\. FAILED$',p.stdout,re.M)
        row=dict(workspace=name,command=' '.join(cmd),exit=p.returncode,failures=failures,
                 counts=[sum(map(int,c)) for c in zip(*results)],suites=len(results))
        if p.returncode:
            row['error']=clean('\n'.join(s for s in p.stdout.splitlines() if 'census differs' in s or s.startswith('error'))[-1500:])
        if census.is_file(): row['census_sha256']=hashlib.sha256(census.read_bytes()).hexdigest()
        evidence['rungs']['3'].append(row)
        print(row,flush=True)
        outcomes.append((results,failures,row.get('census_sha256'),p.returncode))
    assert outcomes[0]==outcomes[1] and outcomes[0][0] and outcomes[0][2]
    if outcomes[0][3]:
        assert outcomes[0][1]==['app_and_declared_fixture_plans']
        for row in evidence['rungs']['3']: assert 'census differs at line 1;' in row['error']
    evidence['integrated']=not outcomes[0][3]
