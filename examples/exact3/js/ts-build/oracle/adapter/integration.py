from pathlib import Path
import re,shutil,subprocess,os,json,sys
root=Path(__file__).resolve().parents[2]
rust=Path(os.environ['RUST_TREE']).resolve()
tmp=Path(os.environ['TMPDIR']).resolve()
tree=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'ts-build'/'overlay'
src=tree/'js/ts-build/src'

def overlay():
    # Isolate the crate and workspace manifests. Other packages use the
    # original read-only files, with their relative workspace layout.
    tree.mkdir(parents=True,exist_ok=True)
    (tree/'js').mkdir(exist_ok=True)
    for directory in [rust,rust/'js']:
        for p in directory.iterdir():
            dst=tree/p.relative_to(rust)
            if p.name in ['.git','target','js','ts-build','Cargo.lock']: continue
            if not dst.is_symlink() and not dst.exists(): dst.symlink_to(p)
    if src.parent.exists(): shutil.rmtree(src.parent)
    shutil.copytree(rust/'js/ts-build',src.parent)
    manifest=src.parent/'Cargo.toml'
    manifest.write_text(manifest.read_text().replace('[dependencies]','[dependencies]\nts-k-ffi = { path = "ffi" }'))
    lock=(rust/'Cargo.lock').read_text()
    a=lock.index('dependencies = [',lock.index('name = "exact-js-ts-build"'))
    b=lock.index(']',a)
    (tree/'Cargo.lock').write_text(lock[:b]+' "ts-k-ffi",\n'+lock[b:]+'\n[[package]]\nname = "ts-k-ffi"\nversion = "0.0.0"\n')
    ffi=src.parent/'ffi'
    ffi.mkdir()
    (ffi/'Cargo.toml').write_text('[package]\nname="ts-k-ffi"\nversion="0.0.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    abi=tmp/'abi'
    objects=[]
    for c in sorted(abi.glob('*.c')):
        flags=[]
        if c.stem=='admit':
            names=set(re.findall(r'\blaser_base_[a-zA-Z_0-9]+',c.with_suffix('.h').read_text()))
            flags=['-D'+n+'=admit_private_'+n for n in sorted(names)]
        subprocess.run(['clang',*flags,'-std=c11','-O3','-ffp-contract=off','-c',c,'-o',c.with_suffix('.o')],check=True)
        objects.append(c.with_suffix('.o'))
    subprocess.run(['ar','rcs',tmp/'libtsbuild.a',*objects],check=True)
    (ffi/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native='+str(tmp)+'");println!("cargo:rustc-link-lib=static=tsbuild");}\n')
    library=''
    for file in sorted(abi.glob('*.rs')):
        code=file.read_text()
        if 'pub fn ts_' not in code and file.stem!='codec': continue
        # Record calls on entry at the generated safe boundary for the audit.
        code=re.sub(r'(pub fn (ts_\w+)\([^\n]+\{\n)',r'\1    eprintln!("TS_K_CALL \2");\n',code)
        library+='pub mod '+file.stem+' {\n'+code+'}\n'
    (ffi/'lib.rs').write_text(library)
    from patch import patch
    patch(src)
    for path in ['src/tests.rs','src/admit_tests.rs','tests/seeded.rs','tests/graph.rs','tests/corpus.rs']:
        assert (src.parent/path).read_bytes()==(rust/'js/ts-build'/path).read_bytes()

def run(package):
    cmd=['cargo','test','--offline','--locked','-p',package,'--','--nocapture']
    log=tmp/(package+'.log')
    with log.open('w') as stream:
        r=subprocess.run(cmd,cwd=tree,stdout=stream,stderr=subprocess.STDOUT)
    out=log.read_text()
    summary=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',out)
    calls=re.findall(r'TS_K_CALL (ts_\w+)',out)
    report=dict(command=' '.join(cmd),exit=r.returncode,passed=sum(int(a) for a,b,c in summary),failed=sum(int(b) for a,b,c in summary),ignored=sum(int(c) for a,b,c in summary),skip_messages=out.count('SKIP'),calls={name:calls.count(name) for name in sorted(set(calls))})
    print(report,flush=True)
    if r.returncode: print(out[-2000:],flush=True)
    return report

if __name__=='__main__':
    overlay()
    results={}
    for pkg in sys.argv[1:] or ['exact-js-ts-build','exact-engine-js-carrier']:
        results[pkg]=run(pkg)
        (tmp/'integration.json').write_text(json.dumps(results,indent=2))
        if results[pkg]['exit']: sys.exit(1)

def skip_test():
    file=src/'define.rs'
    old=file.read_text()
    test='define_args_are_mode_specific_sorted_json_literals'
    cmd=['cargo','test','--offline','--locked','-p','exact-js-ts-build','--lib',test,'--','--nocapture']
    try:
        file.write_text(old[:old.index('    let mut buf = vec!')]+'    Vec::new()\n}\n')
        p=subprocess.run(cmd,cwd=tree,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (tmp/'skip.log').write_text(p.stdout)
        assert p.returncode and '0 passed; 1 failed' in p.stdout and 'TS_K_CALL ts_define' not in p.stdout, p.stdout[-1000:]
        return dict(command=' '.join(cmd),change='bypass ts_define and return no arguments',failed=1)
    finally:
        file.write_text(old)

def cli_cases():
    # Compare actual stdin, stdout, stderr and exit status for early returns.
    # An empty directory makes missing tools deterministic even on a provisioned host.
    env=os.environ.copy()
    env['EXACT_TS_TOOLS_DIR']=str(tmp/'empty')
    (tmp/'empty').mkdir()
    exe=Path(os.environ['CARGO_TARGET_DIR'])/'debug'/'exact-ts-build'
    original=tmp/'original-cli'
    args=json.loads((tmp/'args.json').read_text())
    subprocess.run(['rustc','--edition=2021',rust/'js/ts-build/src/main.rs','-o',original,*args],check=True)
    request=b'{"app_dir":".","contract_dts":"","sources":[],"dev":false,"skip_typecheck":false}'
    cases=[b'{}',b'[]',b'{',b'null',request,request.replace(b'false',b'true'),
           request.replace(b'check":false',b'check":true'),b'["a","",["a"],null,true,false]']
    entries=0
    for data in cases:
        def invoke(binary):
            r=subprocess.run([binary],input=data,cwd=tmp,env=env,capture_output=True)
            return r.returncode,r.stdout,re.sub(rb'TS_K_CALL ts_\w+\n',b'',r.stderr),r.stderr.count(b'TS_K_CALL ts_request')
        a=invoke(original)
        b=invoke(exe)
        assert a[:3]==b[:3] and b[3]==1,(a,b)
        entries+=b[3]
    return dict(command='rustc --edition=2021 src/main.rs then compare against cargo test binary exact-ts-build',cases=len(cases),ts_request=entries)

def reach():
    cmd='cargo test --offline --locked -p exact-js-ts-build --lib --test seeded -- --show-output'
    p=subprocess.run(cmd.split(),cwd=tree,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (tmp/'reach.log').write_text(p.stdout)
    assert not p.returncode,p.stdout[-1000:]
    tests=re.split(r'^---- (\S+) stdout ----$',p.stdout,flags=re.M)
    calls={name:sorted(set(re.findall(r'TS_K_CALL (ts_\w+)',data))) for name,data in zip(tests[1::2],tests[2::2])}
    assert len(calls)==27 and all(calls.values()),calls
    return dict(command=cmd,tests=dict(sorted(calls.items())))
