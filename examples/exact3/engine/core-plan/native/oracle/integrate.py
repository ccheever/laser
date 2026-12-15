"""Replace only the two production modules in a disposable workspace."""
from collections import Counter
import os
from pathlib import Path
import shutil
import re
import subprocess
from check import sha, clean, root, rust, work, target, report


def overlay(dest):
    if not dest.exists():
        def ignore(parent,names):
            return [n for n in names if n in ('.git','target','node_modules')
                    or (Path(parent)/n).resolve()==target]
        shutil.copytree(rust,dest,symlinks=True,ignore=ignore)
    crate=dest/'engine/core-plan'
    for name in ('native_tables.rs','presentation.rs'):
        shutil.copyfile(root/'oracle/adapter'/name,crate/'src'/name)
    src=rust/'engine/core-plan/src/lib.rs'
    (crate/'src/lib.rs').write_text(src.read_text()+'''
#[allow(dead_code, unused_imports)]
mod native_abi { include!(concat!(env!("OUT_DIR"), "/native.rs")); }
''')
    build=(rust/'engine/core-plan/build.rs').read_text()
    assert build.count('fn main() {')==1
    (crate/'build.rs').write_text(build.replace('fn main() {','''fn main() {
    let dir = std::env::var("CP_NATIVE_ABI").unwrap();
    println!("cargo:rerun-if-env-changed=CP_NATIVE_ABI");
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=native");
    println!("cargo:rerun-if-changed={dir}/libnative.a");
    std::fs::copy(format!("{dir}/native.rs"),std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("native.rs")).unwrap();'''))


def integrated():
    dest=work/'overlay'
    overlay(dest)
    failures=[]
    outcomes={}
    for mode,cwd in [('stock',rust),('adapter',dest)]:
        env=dict(os.environ, CP_NATIVE_ABI=str(work/'native'))
        census=work/(mode+'.tsv')
        env['EXACT_CORE_PLAN_CENSUS_OUTPUT']=str(census)
        if mode=='adapter':
            env['CARGO_TARGET_DIR']=str(target/'cp_native_overlay')
        for package in ('exact-core-plan','exact-core-cost'):
            cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package,'--','--test-threads=2']
            print(mode,package,flush=True)
            log=work/(mode+'-'+package+'.log')
            with log.open('w') as stream:
                p=subprocess.run(cmd,cwd=cwd,env=env,stdout=stream,stderr=subprocess.STDOUT)
            output=log.read_text()
            counts=re.findall(r'^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;',output,re.M)
            passed,failed,ignored=[sum(int(c[i]) for c in counts) for i in range(3)]
            result=Counter(re.findall(r'^test (.*?) \.\.\. (ok|FAILED|ignored)',output,re.M))
            row=dict(command=' '.join(cmd),mode=mode,exit=p.returncode,passed=passed,failed=failed,
                     ignored=ignored,failures=[n for n,r in result if r=='FAILED'])
            if package=='exact-core-plan' and census.exists():
                row['census']=sha(census)
            if mode=='stock':
                outcomes[package]=(result,row.get('census'))
            else:
                row['same_outcomes']=(result,row.get('census'))==outcomes[package]
            if p.returncode or failed or not passed or not row.get('same_outcomes',True):
                row['diagnostic']=clean('\n'.join(x for x in output.splitlines() if
                   x.startswith(('error','census differs','thread '))))[:2400]
                failures.append((mode,package))
            report['rungs']['3'].append(row)
            print(row,flush=True)
    if failures: raise RuntimeError(f'Integration failed {failures}')
