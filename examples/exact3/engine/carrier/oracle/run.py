"""Build in a private tree, leaving the reference and the compiler untouched."""
import json, os, platform, re, shutil, subprocess, sys, tempfile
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
    # Record only a successful return from a real native function.
    # Test collection and compilation do not execute these statements.
    bindings=work/(name+'.rs')
    code=bindings.read_text()
    def mark(m):
        start,body=m[0].split('\n',1)
        skip="""
    static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *SKIP.get_or_init(|| std::env::var("PORT_SKIP_BINDING").as_deref() == Ok("FUNCTION")) {
        eprintln!("skipped K entry FUNCTION");
        return Err(LaserError::ContractViolation);
    }
""".replace("FUNCTION",m[1])
        return start+skip+body+"""
    static OBSERVED: std::sync::Once = std::sync::Once::new();
    OBSERVED.call_once(|| {
        if let Some(dir) = std::env::var_os("K_RUN_CALLS") {
            let exe=std::env::current_exe().unwrap();
            let bin=exe.file_name().unwrap().to_str().unwrap();
            let dir=std::path::PathBuf::from(dir);
            let file=dir.join(format!("FUNCTION@{}",bin));
            // A worker built inside a test's temporary workspace is deleted
            // with it. Keep a hard link and the arguments so the negative
            // control can rerun that same executable.
            let kept=dir.join("kept").join(format!("FUNCTION@{}@{}",bin,std::process::id()));
            let _=std::fs::create_dir_all(kept.parent().unwrap());
            let mut record=exe.as_os_str().as_encoded_bytes().to_vec();
            if std::fs::hard_link(&exe,&kept).is_ok() {
                record.push(0);
                record.extend_from_slice(kept.as_os_str().as_encoded_bytes());
                for arg in std::env::args_os().skip(1) {
                    record.push(0);
                    record.extend_from_slice(arg.as_encoded_bytes());
                }
            }
            std::fs::write(file,record).unwrap();
        }
    });""".replace('FUNCTION',m[1])
    marked,n=re.subn(r'^pub fn ((?:es_|ec_|labi_|base_)\w+)\([^\n]*\n(?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;',mark,code,flags=re.M)
    assert n>0
    bindings.write_text(marked)

def negative_controls(calls):
    # Re-run the binary that actually completed this wrapper. A successful
    # compile, a missing executable or an unrelated failure is not a witness.
    refused=[]
    for entry in sorted(set().union(*calls.values())):
        for label in ('linked_vectors','selection','draw_adapter','drawing','suite','cold'):
            if entry not in calls.get(label,()): continue
            for marker in sorted((tree.parent/label).glob(entry+'@*')):
                record=marker.read_bytes().split(b'\0')
                exe=Path(os.fsdecode(record[0]))
                cmd=[exe]
                if not exe.exists() and len(record)>1:
                    # The binary was deleted with its temporary workspace.
                    # Rerun the hard link with the arguments it ran with.
                    cmd=[Path(os.fsdecode(record[1]))]+[os.fsdecode(a) for a in record[2:]]
                elif label not in ('linked_vectors','selection'):
                    cmd.extend(['--nocapture','--test-threads=1'])
                    if label=='cold': cmd.append('--ignored')
                    if label=='draw_adapter': cmd.append('drawing::')
                print('Omit',entry,'in',label,exe.name,flush=True)
                result=subprocess.run(cmd,cwd=crate,env=dict(env,PORT_SKIP_BINDING=entry),
                                      capture_output=True,timeout=300)
                if result.returncode and ('skipped K entry '+entry).encode() in result.stderr:
                    refused.append(entry)
                    break
            if entry in refused: break
        assert entry in refused, (entry, result.returncode, result.stderr[-600:])
    return refused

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
        e['rungs'][3]=dict(suites=suites,completed_native_calls=calls,
                           skipped_entries_refused=skipped,
                           scope='Only paths exercised through K. See coverage.csv.')
        save()
        print(suites)
    finally:
        (crate/'build.rs').unlink()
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
