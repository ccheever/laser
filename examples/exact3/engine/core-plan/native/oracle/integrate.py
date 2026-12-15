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
    for name in ('native_tables.rs','presentation.rs','mounted.rs'):
        shutil.copyfile(root/'oracle/adapter'/name,crate/'src'/name)
    shutil.copyfile(work/'dispatch.rs',crate/'src/dispatch.rs')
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


CMD=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-core-plan',
     '-p','exact-core-cost','--','--test-threads=2']


def collect(mode,code,log,census):
    # Cargo runs package test binaries in order. Include the binary name
    # because several suites use identical unit test names.
    result=Counter()
    counts={}
    package=binary=None
    for line in log.splitlines():
        if line.strip().startswith('Running '):
            binary=line.strip().split(' (')[0]
            m=re.search(r'/exact-core-(plan|cost)/|exact_core_(plan|cost)-',line)
            if m:
                package='exact-core-'+(m[1] or m[2])
        if 'Doc-tests exact_core_' in line:
            binary='doc'
            package=line.split()[-1].replace('_','-')
        test=re.match(r'^test (.*?) \.\.\. (ok|FAILED|ignored)',line)
        if test:
            result[(package,binary,test[1],test[2])]+=1
        status=re.match(r'^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;',line)
        if status:
            if not package: raise ValueError(f'Cannot identify package for {binary}')
            counts.setdefault(package,Counter()).update(dict(zip(
                ['passed','failed','ignored'],map(int,status.groups()))))
    row=dict(command=' '.join(CMD),mode=mode,exit=code,counts=counts,
             failures=[name for _,_,name,status in result if status=='FAILED'])
    if census.is_file():
        row['census']=sha(census)
        row['header']=census.read_text().splitlines()[:2]
    if code:
        row['diagnostic']=clean('\n'.join(x for x in log.splitlines() if
            x.startswith(('error','census differs','thread '))))[:2400]
    return row,(result,counts,row.get('census'))


def integrated():
    from abi import compare
    compare()
    dest=work/'overlay'
    overlay(dest)
    jobs=[]
    for mode,cwd in [('stock',rust),('adapter',dest)]:
        env=dict(os.environ, CP_NATIVE_ABI=str(work/'native'))
        census=work/(mode+'.tsv')
        env['EXACT_CORE_PLAN_CENSUS_OUTPUT']=str(census)
        if mode=='adapter':
            env['CARGO_TARGET_DIR']=str(target/'cp_native_overlay')
        log=work/(mode+'.log')
        with log.open('w') as stream:
            p=subprocess.Popen(CMD,cwd=cwd,env=env,stdout=stream,stderr=subprocess.STDOUT)
        jobs.append((mode,p,log,census))
    failures=[]
    for mode,p,log,census in jobs:
        code=p.wait()
        row,outcomes=collect(mode,code,log.read_text(),census)
        if mode=='stock':
            control=outcomes
        else:
            row['same_outcomes']=outcomes==control
        if (code or not row.get('same_outcomes',True) or not outcomes[0] or
            not all(row['counts'].get(pkg,{}).get('passed') for pkg in ['exact-core-cost','exact-core-plan'])):
            failures.append(mode)
        report['rungs']['3'].append(row)
        print(row,flush=True)
    if failures: raise RuntimeError(f'Integration failed {failures}')
