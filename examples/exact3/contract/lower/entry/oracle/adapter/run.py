import os,re,sys,shutil,subprocess,hashlib
from pathlib import Path
from install import install,lower,here
sys.path.insert(0,str(lower/'oracle'))
sys.path.insert(0,str(here.parent))
from link import prefix,import_records

def integrate(work,tree,run,laser):
    def suite(folder,package):
        out=run('cargo','test','--offline','--locked','-p',package,'--','--show-output',cwd=folder)
        counts=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',out)
        total=[sum(map(int,col)) for col in zip(*counts)]
        cases=sorted(re.findall(r'^test (.+?) \.\.\. (ok|ignored)\b',out,re.M))
        assert cases and total[0]>0 and total[1]==0 and len(cases)==sum(total)
        return total,cases,out
    os.environ['RUST_TEST_THREADS']='2'
    stock={p:suite(tree,p)[:2] for p in ('contract-lower','exact-engine-origin')}
    overlay=work/'rust'
    os.environ['CARGO_TARGET_DIR']=str(Path(os.environ['CARGO_TARGET_DIR'])/'entry-adapter')
    shutil.copytree(tree,overlay,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    root=overlay/'contract/lower/src'
    keys=install(root)
    from controls import instrument,controls
    tests=tree/'contract/lower/tests'
    for f in tests.rglob('*'):
        if f.is_file(): assert (overlay/f.relative_to(tree)).read_bytes()==f.read_bytes()
    fold=import_records(prefix(['cl_styles_fold','cl_styles_class_find','cl_styles_fold_next','cl_styles_fold_grow']))
    fold=fold.replace('@export_abi\npub fn base_', 'fn base_')
    (work/'fold.lsrk').write_text(fold)
    run(laser,'build','fold.lsrk','--release','--lean','--static-lib','libfold.a','--emit-abi','fold_abi')
    ffi=''
    for name,p in [('entry','abi'),('fold','fold_abi'),('batches','batches_abi')]:
        code=(work/p/(name+'.rs')).read_text()
        exports=re.findall(r'^pub fn (cl_\w+)\(',code,re.M)
        ffi+='mod '+name+' {\n'+code+'}\npub use '+name+'::{'+','.join(exports)+'};\n'
    for name in ["memo","capture"]:
        ffi+="pub mod "+name+" {\n"+(work/(name+"_abi")/(name+".rs")).read_text()+"}\n"+(here/(name+"_ffi.rs")).read_text()
    # Record real calls separately per process.
    ffi=instrument(ffi,keys)
    ffi+='''
fn trace(key: &str) {
    use std::io::Write;
    if let Some(dir)=std::env::var_os("ENTRY_TRACE") {
        let path=std::path::PathBuf::from(dir).join(std::process::id().to_string());
        std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap().write_all(format!("{key}\\n").as_bytes()).unwrap();
    }
}
'''
    (work/'ffi.rs').write_text(ffi)
    subprocess.run(['rustc','--edition=2024','--crate-name','cl_ffi','--crate-type=rlib','ffi.rs',
                    '-O','-L',work,'-l','static=entry','-l','static=fold','-l','static=memo','-l','static=batches','-l','static=capture','-o','libcl_ffi.rlib'],cwd=work,check=True)
    # Only the disposable contract-lower build sees the generated ABI.
    wrapper=work/'entry_rustc'
    wrapper.write_text('''#!/usr/bin/env python3
import sys,os
from pathlib import Path
a=sys.argv[1:]
if '--crate-name' in a:
    base=Path(__file__).parent
    a+=['-L','dependency='+str(base)]
    if a[a.index('--crate-name')+1]=='contract_lower':
        a+=['--extern','cl_ffi='+str(base/'libcl_ffi.rlib')]
os.execvp(a[0],a)
''')
    wrapper.chmod(0o755)
    os.environ.update(RUSTC_WRAPPER=str(wrapper),RUST_TEST_THREADS='2',
                      RUSTDOCFLAGS=f'-L dependency={work} --extern cl_ffi={work}/libcl_ffi.rlib')
    report={'fold_sha256':hashlib.sha256(fold.encode()).hexdigest()}
    for package,(expected,original) in stock.items():
        path=work/package
        path.mkdir()
        os.environ['ENTRY_TRACE']=str(path)
        total,cases,out=suite(overlay,package)
        assert total==expected and cases==original,(total,set(cases)^set(original))
        names=''.join(f.read_text() for f in path.iterdir()).splitlines()
        calls={k:names.count(k) for k in sorted(set(names))}
        assert set(calls)<=set(keys),set(calls)-set(keys)
        assert calls['cl_cx_open'] and calls['cl_entry_batches']
        if package=='contract-lower':
            assert calls['cl_entry_memo'] and calls['cl_entry_capture']
            n=int(re.search(r'constant oracle: (\d+) cases, 0 mismatches',out)[1])
            assert n>=1960 and calls['cl_styles_fold']>=n
            report['constant_inputs']=n
        report[package]=dict(passed=total[0],ignored=total[2],stock=expected,matched_names=len(cases),calls=calls)
        print(package,report[package],flush=True)
    report['refused']=controls(root,keys,run,work)
    report['entries']=keys
    assert len(report['refused'])==3*len(keys)
    return report
