import os, re, shutil, subprocess, hashlib
from collections import Counter
from pathlib import Path

def install(root,rust,work):
    dest=work/'overlay'
    if not dest.exists():
        shutil.copytree(rust,dest,symlinks=True,ignore=shutil.ignore_patterns('.git','target','node_modules'))
    crate=dest/'engine/core-plan'
    adapter=root/'oracle/adapter'
    source=(rust/'engine/core-plan/src/code.rs').read_text()
    assert source.count('#[test]')==1
    test=re.search(r'    #\[test\].*?\n    }',source,re.S)[0]
    code=(adapter/'code.rs').read_text().replace('    // Insert the pinned unit test here.',test)
    assert test in code
    (crate/'src/code.rs').write_text(code)
    (crate/'src/code').mkdir(exist_ok=True)
    shutil.copyfile(adapter/'tables.rs',crate/'src/code/tables.rs')
    shutil.copyfile(adapter/'queries.rs',crate/'src/queries.rs')
    build=(rust/'engine/core-plan/build.rs').read_text()
    (crate/'build.rs').write_text(build.replace('fn main() {','''fn main() {
    let abi = env!("BYTECODE_ABI");
    println!("cargo:rustc-link-search=native={abi}");
    println!("cargo:rustc-link-lib=static=cpbc");
    println!("cargo:rerun-if-changed={abi}/libcpbc.a");
    std::fs::copy(format!("{abi}/bytecode.rs"),std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("bytecode.rs")).unwrap();'''))
    return dest

def integrated(root,rust,work,target,config,records):
    dest=install(root,rust,work)
    reference=None
    for label,cwd in [('stock',rust),('adapter',dest)]:
        env=os.environ.copy()
        if cwd==dest: env['CARGO_TARGET_DIR']=str(target/'bytecode_adapter')
        census=work/(label+'.tsv')
        env.update(EXACT_CORE_PLAN_CENSUS_OUTPUT=str(census),BYTECODE_ABI=str(work/'abi'))
        cmd=['cargo','test',*config,'-p','exact-core-plan','-p','exact-core-cost','--no-fail-fast','--','--test-threads=2']
        print(label,*cmd,flush=True)
        log=work/(label+'.log')
        with log.open('w') as f:
            status=subprocess.run(cmd,cwd=cwd,env=env,stdout=f,stderr=subprocess.STDOUT).returncode
        out=log.read_text()
        results=Counter(re.findall(r'^test (.*?) \.\.\. (ok|FAILED|ignored)(?:, .*?)?$',out,re.M))
        suites={}
        for block in re.split(r"^ +Running ",out,flags=re.M)[1:]:
            name=block.splitlines()[0]
            package=next((pkg for pkg in ['exact-core-plan','exact-core-cost'] if pkg in name),None)
            if not package: continue
            totals=suites.setdefault(package,dict(passed=0,failed=0,ignored=0))
            for m in re.finditer(r'^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;',block,re.M):
                for key,value in zip(totals,m.groups()): totals[key]+=int(value)
        counts=Counter()
        for (name,result),n in results.items(): counts[result]+=n
        entry=dict(command=' '.join(cmd),cwd=label,exit=status,passed=counts['ok'],failed=counts['FAILED'],ignored=counts['ignored'],
                   packages=suites,failures=[name for name,result in results if result=='FAILED'])
        if census.exists(): entry['census_sha256']=hashlib.sha256(census.read_bytes()).hexdigest()
        if status:
            entry['errors']=[l for l in out.splitlines() if 'census differs' in l or l.startswith('error')][:20]
        if reference is None: reference=results
        else:
            entry.update(same_tests=results==reference,same_census=census.exists() and (work/'stock.tsv').read_bytes()==census.read_bytes())
        print(entry,flush=True)
        records.append(entry)
    if any(r['exit'] or not r['passed'] or not r.get('same_tests',True) or not r.get('same_census',True) for r in records):
        raise RuntimeError('Integration did not pass. See rung 3.')
