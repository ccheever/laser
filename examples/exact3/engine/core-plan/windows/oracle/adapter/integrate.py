"""Isolated Cargo targets. Never edit the pinned workspace or any Rust test."""
import collections, hashlib, os, re, shutil, subprocess as sp
from pathlib import Path
here=Path(__file__).resolve().parent
crate=Path('engine/core-plan')
cmd='cargo test --locked --offline --no-fail-fast -p exact-core-plan -p exact-engine-origin -- --test-threads=2'.split()

def copy(rust,work):
    tree=work/'tree'
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('target','.git','node_modules'))
    return tree

def execute(rust,work,entries):
    outcomes=[]
    tables=[]
    for mode in ['stock','adapted']:
        tree=rust if mode=='stock' else install(rust,work)
        table=work/(mode+'.tsv')
        table.unlink(missing_ok=True)
        env=dict(os.environ,EXACT_CORE_PLAN_CENSUS_OUTPUT=str(table))
        if mode=='adapted':
            env.update(CP_WINDOWS_ABI=str(work/'abi'),CARGO_TARGET_DIR=str(work/'target'),CARGO_PROFILE_TEST_DEBUG='0')
        log=work/(mode+'.log')
        with log.open('w') as output:
            result=sp.run(cmd,cwd=tree,env=env,stdout=output,stderr=sp.STDOUT)
        row=dict(mode=mode,command=' '.join(cmd),exit=result.returncode)
        text=log.read_text()
        cases=[]
        package=''
        for line in text.splitlines():
            if line.strip().startswith('Running '):
                package=re.search('exact-(core-plan|engine-origin)',line)[0]
                suite=line.split(' (')[0].strip()
            elif line.strip().startswith('Doc-tests '):
                package=line.split()[-1].replace('_','-')
                suite='doc'
            elif m:=re.match(r'^test (.+?) \.\.\. (ok|FAILED|ignored)\b',line):
                cases.append((package,suite,m[1],m[2]))
        for name in ['exact-core-plan','exact-engine-origin']:
            row[name]=dict(collections.Counter(s for p,_,_,s in cases if p==name))
        row['failures']=[c for _,_,c,s in cases if s=='FAILED']
        if result.returncode:
            row['errors']=[l.replace(str(work),'$BUILD').replace(str(rust),'$RUST_TREE') for l in text.splitlines() if l.startswith('error') or 'census differs' in l][:10]
        if table.exists():
            row['census']=hashlib.sha256(table.read_bytes()).hexdigest()
            tables.append(table.read_bytes())
        entries.append(row)
        print(row,flush=True)
        outcomes.append(sorted(cases))
    match=bool(outcomes[0]) and outcomes[0]==outcomes[1] and len(tables)==2 and tables[0]==tables[1]
    entries.append(dict(command='compare outcomes and census bytes',exit=int(not match),cases=len(outcomes[0]),tables=len(tables)))
    # Compare the identical pinned failure, preserving both exit statuses.
    # A new failure, a missing test or a compilation error always fails.
    for row in entries[:2]:
        if not row['exact-core-plan'].get('ok') or not row['exact-engine-origin'].get('ok'):
            raise RuntimeError(row)
        if row['exit'] and not (row['exit']==101 and row['failures']==['app_and_declared_fixture_plans']
                                and any('census differs' in e for e in row.get('errors',[]))
                                and row['errors'][-1]=='error: 1 target failed:'):
            raise RuntimeError(row)
    if not match or entries[0]['exit']!=entries[1]['exit']: raise SystemExit(1)

def change(file,before,after):
    s=file.read_text()
    assert s.count(before)==1,(file.name,before)
    file.write_text(s.replace(before,after))

def install(rust,work):
    tree=copy(rust,work)
    src=tree/crate/'src/state'
    base=rust/crate/'src/state'
    for name in ['list.rs',*[f'list/{n}.rs' for n in ['generations','feedback','forest','nodes','render','invalidation']]]:
        shutil.copyfile(base/name,src/name)
    gen=src/'list/generations.rs'
    original=gen.read_text()
    gen.write_text((here/'generations.rs').read_text()+'\n'+original[original.index('#[cfg(test)]\nmod tests'):])
    change(src/'list.rs','generations::Mounts','generations::Installed')
    change(src/'list.rs','self.mounts.live.insert(id, 1);','self.mounts.keep_or_take(id);')
    for name in ['forest','feedback']:
        change(src/f'list/{name}.rs','mounts.live.get(&id).copied()','mounts.live.get(&id)')
    with (src/'list.rs').open('a') as f:
        for module,file in [('mount_abi','mount'),('abi','windows'),('zero_abi','zero')]:
            f.write(f'\n#[allow(dead_code,unused_imports)] mod {module} {{include!(concat!(env!("OUT_DIR"),"/{file}.rs"));}}\n')
    build=tree/crate/'build.rs'
    shutil.copyfile(rust/crate/'build.rs',build)
    change(build,'fn main() {','''fn main() {
    let source = env!("CP_WINDOWS_ABI");
    println!("cargo:rustc-link-search=native={source}");
    for name in ["mount","windows","zero"] {
        println!("cargo:rustc-link-lib=static={name}");
        println!("cargo:rerun-if-changed={source}/lib{name}.a");
        println!("cargo:rerun-if-changed={source}/{name}.rs");
        std::fs::copy(std::path::Path::new(source).join(format!("{name}.rs")),
            std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join(format!("{name}.rs"))).unwrap();
    }
''')
    from .overlay import overlay
    overlay(src,change)
    return tree
