"""Build in a private tree, leaving the reference and the compiler untouched."""
import hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path

root = Path.cwd()
def indent(line):
    # Snapshot digest uses two spaces per level. Joined K needs one convention.
    body=line.lstrip(" ")
    return "\t"*((len(line)-len(body))//2)+body

name = "carrier"
pkg, dep = ('exact-engine-carrier', 'caltrain')
env = os.environ
mode = sys.argv[1:]
if mode not in ([], ['build'], ['bench'], ['record'], ['generate'], ['integrate']):
    sys.exit('usage: ./check.sh [build|bench|record|generate|integrate]')
target = Path(env['CARGO_TARGET_DIR']).resolve()
work = target / ('port_' + name)
work.mkdir(parents=True, exist_ok=True)
env.update(CARGO_PROFILE_RELEASE_LTO='false', TMPDIR=str(work), K_ABI=str(work), CARGO_NET_OFFLINE='true',
           CARGO_TARGET_DIR=str(target/name))
laser = env['LASER']
oracle = root / 'oracle'
bench = mode == ['bench']
build_only = mode == ['build']
# A compiler installed outside a git checkout carries the exported pin.
def compiler_pin():
    pin = env.get("K_PIN") or env.get("LASER_PIN")
    exe = Path(shutil.which(laser) or laser).resolve()
    base = exe.parent.parent.parent
    if (base/'.git').exists() and exe.parent.parent.name == 'target':
        live = subprocess.check_output(['git','-C',base,'rev-parse','HEAD'],text=True).strip()
        if pin and live != pin:
            sys.exit("LASER checkout differs from the exported compiler pin")
        pin = live
    if not pin:
        sys.exit("set K_PIN or LASER_PIN to the compiler commit")
    return pin

e = dict(compiler_pin=compiler_pin(), host=platform.platform(), rungs={})
# The native arms compile with the first clang on PATH.
e['clang'] = subprocess.check_output(['clang','--version'],text=True).splitlines()[0]
if not build_only:
    ref = Path(env['RUST_TREE']).resolve()
    rustc = subprocess.check_output(['rustc','--version'],text=True).strip()
    toolchain = (ref/'rust-toolchain.toml').read_text()
    assert rustc.split()[1] == re.search(r'channel\s*=\s*"([^"]+)"',toolchain)[1]
    e.update(rustc=rustc, rust_pin=env['EXACT3_PIN'])
output = work / ('evidence.json' if not mode else mode[0]+'.json')
def save():
    assert e['compiler_pin']==compiler_pin(), 'compiler changed, repeat check'
    if not bench:
        draft=output.with_suffix('.tmp')
        draft.write_text(json.dumps(e,indent=2)+'\n')
        draft.replace(output)

def run(*cmd, cwd=work, reject=False):
    cmd = list(map(str, cmd))
    label = ' '.join(cmd).replace(laser, '$LASER').replace(str(work),'$WORK').replace(str(root),'.')
    print(label, flush=True)
    p = subprocess.run(cmd, env=dict(env,CCC_OVERRIDE_OPTIONS='x-fuse-ld=lld') if cmd[0]==laser and sys.platform=='darwin' else env, cwd=cwd, capture_output=True, text=True)
    log = p.stdout + p.stderr
    if reject:
        (work/(cmd[2]+'.log')).write_text(log)
    elif not any('mutant_' in part for part in cmd):
        (work/'latest.log').write_text(log)
    if reject and p.returncode and '"failed"' in p.stdout:
        mutation=json.loads(p.stdout)
        if (mutation['failed']>0 and mutation['passed']+mutation['failed']==expected_tests
                and set(mutation['arms'])=={'native-o3','native-asan-ubsan','pilot'}):
            return
    if reject:
        sys.exit('mutation survived or failed to execute')
    if p.returncode:
        e['failure'] = dict(command=label, output=log[-1600:].replace(str(work),'$WORK'))
        save()
        sys.exit(log[-2400:] or 'mutation survived')
    return p.stdout

def example(kind):
    target = 'k_'+name+'_'+kind
    path = crate/'examples'/(target+'.rs')
    path.parent.mkdir(exist_ok=True)
    shutil.copy(oracle/(kind+'.rs'), path)
    if kind in ('bench','generated'):
        source=(oracle/'adapter/lib.rs').read_text()
        extent=source[source.index('fn extent('):source.index('pub use build::')]
        if kind=='bench':
            part=source[source.index('pub struct Adapter'):source.index('pub fn args_json')]
        else:
            part=source[source.index('pub fn args_json'):source.index('pub fn serve<')]
            # The adapter's own manifest code, so generated manifests reach
            # the same loans, retries and refusal texts as the crate.
            manifest=(oracle/'adapter/manifest.inc').read_text()
            part+='use std::path::Path;\n'+manifest[manifest.index('fn manifest_part('):manifest.index('fn package(')].replace('crate::extent','extent').replace('fn manifest_part(','pub fn manifest_part(')
            # Private Rust reference for the differential only. Read before
            # installing the adapter. No K input is generated here.
            stock=(crate/'src/build.rs').read_text()
            (work/'paths.rs').write_text(stock[stock.index('fn manifest_path_deps('):stock.index('#[derive(Default)]\nstruct CacheKey')])
        (work/'adapter.inc').write_text(extent+part)
        run('cargo','rustc' ,'--offline','--locked','--release','-p',pkg,'--example',target,'--','-L',work,'-lstatic=k'+name,cwd=tree)
        exe=Path(env["CARGO_TARGET_DIR"])/'release/examples'/target
        if kind=='generated':
            return run(exe, cwd=tree)
        data=run('time','-l' if sys.platform=='darwin' else '-v',exe)
        print(next(line for line in (work/'latest.log').read_text().splitlines() if 'maximum resident' in line.lower()))
        return data
    args=[]
    return run('cargo','run','--offline','--locked',*args,'-p',pkg,'--example',target,cwd=tree)

def join():
    return '\n'.join(indent(line) for p in (root/'order').read_text().split() for line in (root/p).read_text().splitlines() if not line.startswith('from '))

def build():
    # Each vendored base or TOML file must equal a published snapshot, and
    # the newest snapshot that publishes it (WORKAROUNDS R13).
    snapshots = sorted((root.parents[1]/"base/snapshot").iterdir())
    assert snapshots, "no published base snapshots in this checkout"
    vendored = {}
    for group, sub in [("base", ""), ("toml", "toml")]:
        for copy in sorted((root/"vendor"/group).glob("*.lsrk")):
            published = [d for d in snapshots if (d/sub/copy.name).is_file()]
            equal = [d.name for d in published if (d/sub/copy.name).read_bytes()==copy.read_bytes()]
            label = group+'/'+copy.name
            live = root.parents[1]/"base"/sub/copy.name
            if not published and group == "toml":
                # The TOML diagnostic formatter is published only in base/toml,
                # with its own evidence. Require the live file byte for byte.
                assert live.is_file() and live.read_bytes()==copy.read_bytes(), label+" differs from base/toml"
                print(label, "equals base/toml (published in no snapshot)", flush=True)
                vendored[label] = "base/toml"
                continue
            print(label, "equals snapshot", ', '.join(equal) or 'NONE', flush=True)
            assert equal, label+" equals no published snapshot"
            assert published[-1].name in equal, label+" is older than snapshot "+published[-1].name
            vendored[label] = published[-1].name
    e['vendored_base'] = vendored
    # Every other vendored copy must equal its live source by content, or
    # match both hashes recorded with the reason for the difference.
    rules = [l.split('\t') for l in (oracle/'vendor-sources.tsv').read_text().splitlines() if l and not l.startswith('#')]
    sources = {}
    for copy in sorted((root/'vendor').rglob('*.lsrk')):
        rel = copy.relative_to(root/'vendor').as_posix()
        if rel.startswith(('base/','toml/')): continue
        match = [r for r in rules if rel==r[0] or (r[0].endswith('/') and rel.startswith(r[0]))]
        assert match, rel+" has no source in oracle/vendor-sources.tsv"
        rule = max(match, key=lambda r: len(r[0]))
        source = root.parents[1]/(rule[1]+rel[len(rule[0]):] if rule[0].endswith('/') else rule[1])
        assert source.is_file(), rel+" source "+str(source)+" is missing"
        if len(rule) > 2:
            digest = lambda f: hashlib.sha256(f.read_bytes()).hexdigest()
            assert (digest(copy), digest(source)) == (rule[2], rule[3]), rel+" or its source changed since the recorded difference"
            sources[rel] = 'differs: '+rule[4]
        else:
            assert source.read_bytes() == copy.read_bytes(), rel+" differs from "+str(source.relative_to(root.parents[1]))
            sources[rel] = 'equals '+str(source.relative_to(root.parents[1]))
    print(len(sources), "other vendored copies checked", flush=True)
    e['vendored_sources'] = sources
    src = name+'.lsrk'
    joined = join()
    names = re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)', joined, re.M)
    assert len(set(names)) == len(names), "duplicate declarations in joined K"
    (work/src).write_text(joined)
    report = dict(commands=['laser verify --lean --json','laser build --release --lean --emit-abi .','laser build --release --lean --target=wasm32'])
    for target in ['native64','wasm32']:
        flags = ['--target='+target,'--lean']
        v = json.loads(run(laser,'verify',src,*flags,'--json'))
        assert v['lean_certify_ok'] and v['ok']
        n = v['lean_approved_sites']
        report[target] = dict(approved=n, residual=v['lean_total_sites']-n)
        if target=='native64':
            run(laser,'build',src,*flags,'--release','--emit-abi','.')
            run('clang','-O3','-ffp-contract=off','-std=c11','-c',name+'.c','-o',name+'.o')
            archive='libk'+name+'.a'
            (work/archive).unlink(missing_ok=True)
            run('llvm-ar' if shutil.which('llvm-ar') else 'ar','rcs',archive,name+'.o')
        else:
            run(laser,'build',src,*flags,'--release','-o',name+'.wasm')
    e['rungs'][1] = report
    save()

def replay():
    vectors = example('vectors')
    expected = oracle/'vectors.lsrk'
    if sys.argv[1:] == ['record']:
        (work/'vectors.lsrk').write_text(vectors)
        return
    global expected_tests
    assert expected.read_text()==vectors, 'Rust vectors changed'
    src = join()+'\n'+(oracle/'replay.lsrk').read_text()+'\n'+vectors
    (work/'replay.lsrk').write_text(src)
    # Update 7: a loaded host can pass the default five-minute native limit.
    # A report must name every file asked for, each complete (version 2).
    test = ['--target=native64','--json','--native-timeout-ms','3600000']
    v = json.loads(run(laser,'test','replay.lsrk',*test))
    expected_tests=src.count('fn test_')
    assert [x['status'] for x in v.get('entries',[])]==['complete'] and not v.get('entry_errors'), v.get('entries')
    assert v['ok'] and v['passed']==expected_tests and set(v['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    run(laser,'build','replay.lsrk','--target=wasm32','--release','--lean','--wasm-ld-arg', '-zstack-size=1048576','-o','replay.wasm')
    wasm = run('node',oracle/'wasm.js','replay.wasm')
    assert int(wasm.split()[0]) == v['passed']
    mutations = (oracle/'mutations.txt').read_text().splitlines()
    from concurrent.futures import ThreadPoolExecutor
    original=join()
    def refuse(item):
        i,pair=item
        a,b = (part.replace(r'\n\t','\n\t').replace(r'\t','\t') for part in pair.split(' => '))
        assert original.count(a)==1,a
        path=work/('mutant_'+str(i)+'.lsrk')
        path.write_text(src.replace(a,b,1))
        try:
            run(laser,'test',path.name,*test,reject=True)
            binary=path.with_suffix('.wasm')
            run(laser,'build',path.name,'--target=wasm32','--dev','--lean',
                '--wasm-ld-arg','-zstack-size=1048576','-o',binary.name)
            refusal=run('node',oracle/'wasm.js',binary.name,'--mutant',expected_tests)
            assert refusal.startswith('refused laser_test_'), refusal
            path.with_suffix('.wasm.log').write_text(refusal)
        except SystemExit:
            print('SURVIVED or failed to execute:',pair,flush=True)
            return False
        return True
    with ThreadPoolExecutor(max_workers=min(4,int(env.get('MUTATION_JOBS','1')))) as pool:
        results=list(pool.map(refuse,enumerate(mutations)))
    assert all(results), [p for p,ok in zip(mutations,results) if not ok]
    e['rungs'][2] = dict(commands=['cargo run --offline --locked -p '+pkg+' --example k_'+name+'_vectors','laser test replay.lsrk --target=native64 --json','node oracle/wasm.js replay.wasm','laser test mutant_<index>.lsrk --target=native64 --json',
                                  'laser build mutant_<index>.lsrk --target=wasm32 --dev --lean --wasm-ld-arg -zstack-size=1048576',
                                  'node oracle/wasm.js mutant_<index>.wasm --mutant <tests>'],
                        tests=v['passed'],arms=v['arms'],wasm=v['passed'],mutations=len(mutations),wasm_refused=sum(results))
    save()

def generated():
    result=json.loads(example('generated'))
    # Every stream compares at least a million inputs. Only the count of
    # edited documents that happen to stay valid is smaller by design.
    assert result and all(n>=1_000_000 for k,n in result.items() if k!='edited_documents_written'), result
    e['generated']=dict(command='cargo rustc --offline --locked --release -p '+pkg+
                       ' --example k_'+name+'_generated, then run the linked example', compared=result)
    save()

def observe_bindings():
    # Every native binding learns its call site (#[track_caller]). A run
    # with K_RUN_CALLS records each binding and adapter site that returned
    # from K once per process. PORT_SKIP_BINDING makes one binding fail
    # everywhere; PORT_PROBE makes one call site return a zeroed or a
    # perturbed result. Test collection and compilation run none of this.
    bindings=work/(name+'.rs')
    code=bindings.read_text()
    def mark(m):
        start,body=m[0].split('\n',1)
        enter="""
    let __site = std::panic::Location::caller();
    let __probe = __port::probe("FUNCTION", __site);
    if __probe == 1 {
        eprintln!("skipped K entry FUNCTION");
        return Err(LaserError::ContractViolation);
    }
    if __probe == 2 {
        eprintln!("zeroed K result FUNCTION");
        return Ok(Default::default());
    }
""".replace("FUNCTION",m[1])
        leave="""
    __port::observe("FUNCTION", __site);
    if __probe == 3 {
        eprintln!("perturbed K result FUNCTION");
        return Ok(__port::Flip::flip(out_ret));
    }""".replace('FUNCTION',m[1])
        return '#[track_caller]\n'+start+enter+body+leave
    marked,n=re.subn(r'^pub fn ((?:es_|ec_|labi_|base_)\w+)\([^\n]*\n(?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;',mark,code,flags=re.M)
    assert n>0
    records=''.join('    impl Flip for super::%s { fn flip(self) -> Self { self } }\n'%r for r in sorted(set(re.findall(r'^pub struct (\w+)',code,re.M))) if r not in ('LaserSlice','LaserMutSlice'))
    port="""
pub mod __port {
    use std::sync::{Mutex, OnceLock};
    // A perturbed result: integers change their lowest bit, a bool flips.
    pub trait Flip { fn flip(self) -> Self; }
    impl Flip for bool { fn flip(self) -> Self { !self } }
    impl Flip for u8 { fn flip(self) -> Self { self ^ 1 } }
    impl Flip for u32 { fn flip(self) -> Self { self ^ 1 } }
    impl Flip for u64 { fn flip(self) -> Self { self ^ 1 } }
    impl Flip for i32 { fn flip(self) -> Self { self ^ 1 } }
    impl Flip for i64 { fn flip(self) -> Self { self ^ 1 } }
    impl Flip for f64 { fn flip(self) -> Self { f64::from_bits(self.to_bits() ^ 1) } }
    impl Flip for () { fn flip(self) -> Self {} }
RECORDS
    fn site(at: &std::panic::Location<'_>) -> String {
        let file = at.file().rsplit(['/', '\\\\']).next().unwrap_or(at.file());
        format!("{}:{}", file, at.line())
    }
    pub fn probe(binding: &str, at: &std::panic::Location<'_>) -> u8 {
        static SKIP: OnceLock<Option<String>> = OnceLock::new();
        static PROBE: OnceLock<Option<String>> = OnceLock::new();
        if SKIP.get_or_init(|| std::env::var("PORT_SKIP_BINDING").ok()).as_deref() == Some(binding) {
            return 1;
        }
        let Some(p) = PROBE.get_or_init(|| std::env::var("PORT_PROBE").ok()) else { return 0 };
        match p.strip_prefix(&format!("{}@{}@", binding, site(at))) {
            Some("zero") => 2,
            Some("flip") => 3,
            _ => 0,
        }
    }
    pub fn observe(binding: &str, at: &std::panic::Location<'_>) {
        static DIR: OnceLock<Option<std::path::PathBuf>> = OnceLock::new();
        static SEEN: Mutex<Vec<String>> = Mutex::new(Vec::new());
        let Some(dir) = DIR.get_or_init(|| std::env::var_os("K_RUN_CALLS").map(Into::into)) else { return };
        let key = format!("{}@{}", binding, site(at));
        {
            let mut seen = SEEN.lock().unwrap();
            if seen.contains(&key) { return; }
            seen.push(key.clone());
        }
        let exe = std::env::current_exe().unwrap();
        let bin = exe.file_name().unwrap().to_str().unwrap();
        // A worker built inside a test's temporary workspace is deleted
        // with it. Keep a hard link and the arguments so a control can
        // rerun that same executable.
        let kept = dir.join("kept").join(format!("{}@{}@{}", key, bin, std::process::id()));
        let _ = std::fs::create_dir_all(kept.parent().unwrap());
        let mut record = exe.as_os_str().as_encoded_bytes().to_vec();
        if std::fs::hard_link(&exe, &kept).is_ok() {
            record.push(0);
            record.extend_from_slice(kept.as_os_str().as_encoded_bytes());
            for arg in std::env::args_os().skip(1) {
                record.push(0);
                record.extend_from_slice(arg.as_encoded_bytes());
            }
        }
        std::fs::write(dir.join(format!("{}@{}", key, bin)), record).unwrap();
    }
}
""".replace('RECORDS',records)
    assert marked.count('} // mod ffi')==1
    bindings.write_text(marked.replace('} // mod ffi',port+'} // mod ffi'))

LABELS=('linked_vectors','selection','edges','draw_adapter','drawing','suite','cold')

def witness(label,marker):
    # The binary that completed the call, with the arguments it ran with
    # when it was deleted with a temporary workspace.
    record=marker.read_bytes().split(b'\0')
    exe=Path(os.fsdecode(record[0]))
    cmd=[exe]
    if not exe.exists() and len(record)>1:
        cmd=[Path(os.fsdecode(record[1]))]+[os.fsdecode(a) for a in record[2:]]
    elif label not in ('linked_vectors','selection'):
        cmd.extend(['--nocapture','--test-threads=1'])
        if label=='cold': cmd.append('--ignored')
        if label=='draw_adapter': cmd.append('drawing::')
    return exe,cmd

def rerun(cmd,extra):
    # A hang counts as a failure the check would see; kill the whole group.
    p=subprocess.Popen(cmd,cwd=crate,env=dict(env,**extra),stdout=subprocess.PIPE,stderr=subprocess.PIPE,start_new_session=True)
    try:
        out,err=p.communicate(timeout=600)
        rerun.out=out
        return p.returncode,err
    except subprocess.TimeoutExpired:
        os.killpg(p.pid,9)
        p.communicate()
        rerun.out=b''
        return 'timeout',b''

def negative_controls(calls):
    # Re-run the binary that actually completed this wrapper. A successful
    # compile, a missing executable or an unrelated failure is not a witness.
    refused=[]
    for entry in sorted(set().union(*calls.values())):
        for label in LABELS:
            if entry not in calls.get(label,()): continue
            for marker in sorted((tree.parent/label).glob(entry+'@*')):
                exe,cmd=witness(label,marker)
                print('Omit',entry,'in',label,exe.name,flush=True)
                code,err=rerun(cmd,dict(PORT_SKIP_BINDING=entry))
                if code and ('skipped K entry '+entry).encode() in err:
                    refused.append(entry)
                    break
            if entry in refused: break
        assert entry in refused, (entry, code, err[-600:])
    return refused

def test_ranges(lines):
    # Line ranges of #[test] functions, which are not adapter paths.
    ranges=[]
    for i,line in enumerate(lines):
        if line.strip()=='#[test]':
            j=i+1
            while not re.match(r'\s*(pub )?fn ',lines[j]): j+=1
            depth=0; k=j; started=False
            while k<len(lines):
                depth+=lines[k].count('{')-lines[k].count('}')
                started=started or '{' in lines[k]
                if started and depth<=0: break
                k+=1
            ranges.append((i,k))
    return ranges

def rust_paths():
    # Every function the adapter defines either calls K or is named in
    # oracle/rust-paths.tsv with the reason Rust answers there (F2).
    listed={}
    for row in (oracle/'rust-paths.tsv').read_text().splitlines()[1:]:
        f,fn,why=row.split('\t')
        assert why.strip(), row
        listed[(f,fn)]=why
    bodies=[]
    for path in sorted(list((oracle/'adapter').glob('*.rs'))+list((oracle/'adapter').glob('*.inc'))):
        if path.name=='link.rs': continue
        lines=path.read_text().split('\n')
        tests=test_ranges(lines)
        i=0
        while i<len(lines):
            m=re.match(r'^\s*(?:pub(?:\([^)]*\))? )?fn (\w+)',lines[i])
            if not m or any(a<=i<=b for a,b in tests):
                i+=1; continue
            depth=0; k=i; started=False
            while k<len(lines):
                depth+=lines[k].count('{')-lines[k].count('}')
                started=started or '{' in lines[k]
                if (started and depth<=0) or (not started and lines[k].rstrip().endswith(';')): break
                k+=1
            bodies.append((path.name,m[1],'\n'.join(lines[i+1:k+1])))
            i+=1
    # A function reaches K when it calls a binding, or calls an adapter
    # function that does (by name, to a fixed point).
    reach={(f,fn) for f,fn,body in bodies if re.search(r'ffi::\w+\(',body)}
    grew=True
    while grew:
        grew=False
        for f,fn,body in bodies:
            if (f,fn) not in reach and any(re.search(r'(?<![\w])'+g+r'\s*(::<[^>]*>)?\(',body) for _,g in reach):
                reach.add((f,fn))
                grew=True
    found={(f,fn) for f,fn,body in bodies if (f,fn) not in reach}
    assert found==set(listed), dict(unlisted=sorted(found-set(listed)),stale=sorted(set(listed)-found))
    return len(listed)

def site_probes(calls, printed):
    # Each K call site in the installed adapter, outside #[test] functions,
    # must be reached by a run, and a zeroed or perturbed result at that
    # site alone must make a run that reached it fail. An adapter path that
    # calls K and answers in Rust anyway is refused here (F2).
    sites={}
    for path in sorted((crate/'src').rglob('*.rs')):
        lines=path.read_text().split('\n')
        tests=test_ranges(lines)
        for i,line in enumerate(lines):
            if any(a<=i<=b for a,b in tests): continue
            for binding in re.findall(r'ffi::(\w+)\(',line):
                sites[binding+'@'+path.name+':'+str(i+1)]=binding
    seen={}
    for label in LABELS:
        directory=tree.parent/label
        if not directory.is_dir(): continue
        for marker in directory.iterdir():
            if marker.is_file():
                key='@'.join(marker.name.split('@')[:2])
                seen.setdefault(key,[]).append((label,marker))
    unreached=sorted(set(sites)-set(seen))
    assert not unreached, ('adapter K call sites no run reached', unreached)
    refused={}
    for key in sorted(sites):
        for mode in ('zero','flip'):
            for label,marker in sorted(seen[key],key=lambda x: LABELS.index(x[0])):
                exe,cmd=witness(label,marker)
                print('Probe',key,mode,'in',label,exe.name,flush=True)
                code,err=rerun(cmd,dict(PORT_PROBE=key+'@'+mode))
                # The example runs pass by printing what Rust printed.
                if not code and label in printed and rerun.out!=printed[label]:
                    code='output'
                print('  ->',code or 'passed',flush=True)
                if code:
                    refused[key]=dict(mode=mode,label=label,exit=code)
                    break
            if key in refused: break
    survived=sorted(set(sites)-set(refused))
    assert not survived, ('a corrupted K result at these sites changed no run', survived)
    return dict(sites=len(sites),reached=len(sites),refused=len(refused),
                zeroed=sum(r['mode']=='zero' for r in refused.values()),
                perturbed=sum(r['mode']=='flip' for r in refused.values()),
                by_output=sum(r['exit']=='output' for r in refused.values()),
                hung=sum(r['exit']=='timeout' for r in refused.values()),
                by_site={k:'%s %s %s'%(r['mode'],r['label'],r['exit']) for k,r in sorted(refused.items())})

def integrate():
    adapter = oracle/'adapter'
    suites = {}
    calls = {}
    def observe(label):
        directory=tree.parent/label
        directory.mkdir()
        env['K_RUN_CALLS']=str(directory)
    def collect(label):
        directory=Path(env.pop('K_RUN_CALLS'))
        calls[label]=sorted({p.name.split('@')[0] for p in directory.iterdir() if p.is_file()})
    observe_bindings()
    shutil.copy(adapter/'link.rs',crate/'build.rs')
    try:
        for path in adapter.glob('*.rs'):
            if path.name!='link.rs':
                shutil.copy(path,crate/'src'/path.name)
        if (adapter/'install.py').exists():
            run(sys.executable,adapter/'install.py',cwd=crate)
        def test(label,packages,extra=()):
            args = ['cargo','test','--offline','--locked','--no-fail-fast']
            for p in packages: args.extend(['-p',p])
            args.extend(extra)
            observe(label)
            log = run(*args,cwd=tree)
            collect(label)
            results = re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
            assert results and all(int(row[1])==0 for row in results)
            suites[label] = dict(command=' '.join(args),passed=sum(int(row[0]) for row in results),ignored=sum(int(row[2]) for row in results))
            (work/(label+'.log')).write_text(log)
        test('suite',[pkg,dep])
        if name=='carrier':
            test('cold',[pkg],['--test','built','--','--ignored','--test-threads=1'])
            test('draw_adapter',[pkg],['--config',"build.rustflags=['--cfg','exact_canvas_draw']",'--lib','drawing::'])
            test('drawing',[pkg],['--config',"build.rustflags=['--cfg','exact_canvas_draw']",'--test','drawing'])
            # Public-API tests of paths the pinned tests never make depend on
            # K's answer. The same file passes against the original crate.
            shutil.copy(oracle/'edges.rs',crate/'tests'/'port_edges.rs')
            test('edges',[pkg],['--config',"build.rustflags=['--cfg','exact_canvas_draw']",'--test','port_edges'])
            assert suites['edges']['passed']==5, suites['edges']
        observe('linked_vectors')
        linked=example('vectors')
        collect('linked_vectors')
        (work/'linked_vectors.lsrk').write_text(linked)
        assert linked==(oracle/'vectors.lsrk').read_text(), 'adapter vector mismatch'
        suites['linked_vectors']=dict(command='cargo run --offline --locked -p '+pkg+' --example k_'+name+'_vectors', matched=linked.count('fn test_'))
        required=set("""base_extent base_hex labi_message ec_index ec_room ec_stderr ec_answer ec_answer_line ec_args ec_artifact ec_ask_line ec_cache ec_cargo ec_command ec_config ec_draw ec_draw_message ec_env ec_failure ec_file ec_frame ec_frame_path ec_hash ec_hear ec_io_error ec_listing ec_main ec_module ec_path ec_post ec_process ec_queue ec_recorder ec_roster ec_runner ec_serve ec_source ec_stream ec_surface ec_unpack ec_walk ec_worker labi_decode labi_encode""".split())
        missing=required.difference(*(set(names) for names in calls.values()))
        assert not missing, sorted(missing)
        assert calls['linked_vectors']
        skipped=negative_controls(calls)
        assert required.issubset(skipped)
        rust_only=rust_paths()
        probes=site_probes(calls,dict(linked_vectors=linked.encode()))
        e['rungs'][3]=dict(suites=suites,completed_native_calls=calls,
                           skipped_entries_refused=skipped,
                           adapter_site_probes=probes,
                           adapter_functions_answering_in_rust=rust_only,
                           scope='Only paths exercised through K. See coverage.csv.')
        save()
        print(suites)
    finally:
        (crate/'build.rs').unlink()
        (crate/'tests'/'port_edges.rs').unlink(missing_ok=True)
        shutil.copytree(ref/'engine'/name/'src',crate/'src',dirs_exist_ok=True)

build()
if build_only:
    sys.exit()
# Never reuse a previous overlay, even after an interrupted run.
with tempfile.TemporaryDirectory(dir=work) as temp:
    tree=Path(temp)/'exact'
    crate=tree/'engine'/name
    shutil.copytree(ref,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    if mode == ['generate']:
        generated()
        print(e['generated'])
    elif bench:
        print(example('bench'))
    else:
        if mode != ['integrate']:
            replay()
        if not mode:
            generated()
        if mode != ['record']:
            integrate()
        print(e)
