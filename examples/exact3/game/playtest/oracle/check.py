import csv, os, json, sys, re, platform, hashlib, subprocess, collections, struct, shutil
from pathlib import Path
from library import joined, verify_vendor
from concurrent.futures import ThreadPoolExecutor

here = Path.cwd()
work = Path(os.environ["WORK"]).resolve()
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
root = Path(os.environ["RUST_TREE"]).resolve()
game = root / 'game'
laser = os.environ["LASER"]
bench = sys.argv[1:] == ['bench']
pin = Path(os.environ.get("KPORT", ".")) / 'compiler-pin'
report = dict(exact3=os.environ["EXACT3_PIN"],
              compiler=os.environ.get("K_PIN") or os.environ.get("LASER_PIN"),
              binary_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
              host=platform.platform(), commands=[], rungs={}, passed=False)
print(work, flush=True)

def clean(text):
    for key, path in [('WORK',work), ('TARGET',target), ('TARGET',os.environ['CARGO_TARGET_DIR']),
                      ('RUST_TREE',root),
                      ('LASER',laser), ('PORT',here)]:
        text=text.replace(str(path), '$'+key)
    return text

def run(*args, cwd=here, negative=False, env=None, test_entry=False):
    cmd=list(map(str,args))
    # macOS 27 SDK stubs can require newer TAPI support than ld64.lld.
    # Ask Clang to use the SDK default for native test executables only.
    apple_link = sys.platform=='darwin' and cmd[0]==laser and cmd[1] in ('run','test')
    if apple_link:
        env=dict(os.environ if env is None else env)
        prior=env.get('CCC_OVERRIDE_OPTIONS','#')
        env['CCC_OVERRIDE_OPTIONS']=prior+' x-fuse-ld=lld'
    alter=env and env.get("PT_ALTER")
    p=subprocess.run(cmd,cwd=cwd,env=env,text=True,stdout=subprocess.PIPE,
                     stderr=subprocess.STDOUT,timeout=60 if alter else None)
    entry=dict(cmd=clean(' '.join(cmd)),cwd=clean(str(cwd)),status=p.returncode)
    if apple_link:
        entry['clang_override']='x-fuse-ld=lld'
    if env and 'PT_SKIP' in env:
        entry['skip']=env['PT_SKIP']
    report['commands'].append(entry)
    if test_entry:
        result=json.loads(p.stdout)
        if any(e['status']=='invalidated' for e in result['entries']):
            entry['invalidated']=True
            return p.stdout
        assert p.returncode==int(negative), (entry,result)
    if env and 'PT_PROBE' in env:
        entry.update(probe=env['PT_PROBE'],binding=cmd[-1])
        assert p.returncode==0,(entry,p.stdout[-1000:])
        return p.stdout
    if alter:
        entry["alter"]=alter
        assert p.returncode==0 or (p.returncode==101 and "test result: FAILED" in p.stdout),entry
        return p.stdout
    if cmd==[str(work/'generated')] and p.returncode:
        print(p.stdout,flush=True)
    if (p.returncode!=0)!=negative:
        entry['output']=clean(p.stdout[-4000:])
        print(entry['output'])
        raise RuntimeError(entry['cmd'])
    return p.stdout

def native_tests(path, family=None):
    """Update 7 distinguishes test failures from invalidated native runs."""
    names=set(re.findall(r"^(?:pub )?fn (test_\w+)\(",path.read_text(),re.M))
    assert names, path
    for attempt in range(2):
        data=json.loads(run(laser,'test',path,'--json','--native-timeout-ms','3600000',
                            negative=family is not None, test_entry=True))
        assert data['test_report_version']==2 and not data['entry_errors'],data
        entry,=data['entries']
        assert Path(entry['path']).resolve()==path.resolve()
        if entry['status']=='invalidated' and not attempt:
            print("invalidated native run, retrying",path.name,flush=True)
            continue
        assert entry['status']=='complete' and not entry['error'],entry
        results={t['name']:t['status'] for t in entry['tests']}
        assert results.keys()==names and len(entry['tests'])==len(names)
        assert set(results.values())<={'passed','failed'},entry
        failed=sorted(name for name,status in results.items() if status=='failed')
        assert len(failed)==data['failed'] and len(names)-len(failed)==data['passed']
        if family is None:
            assert data['ok'] and not failed,data
            print(f"{path.name} {len(names)}/{len(names)} passed",flush=True)
        else:
            assert not data['ok'] and any(n.startswith('test_pt_'+family+'_') for n in failed),data
            report.setdefault('mutation_failures',[]).append(failed)
        return len(names)

def rust_args():
    crates=['playtest','core','data','id_pass','replay']
    data=run('cargo','build','--offline','--locked','--release','--message-format=json',
        *sum((['-p','exact-game-'+c.replace('_','-')] for c in crates),[]), '-p', 'libm', cwd=game)
    paths=set()
    libs={}
    for event in artifacts(data):
        for name in event['filenames']:
            f=Path(name)
            if f.suffix in ('.rlib','.dylib','.so'):
                paths.add(f.parent)
            if f.suffix=='.rlib':
                libs[event['target']['name']]=f
    args=['rustc','--edition=2021','-O','-Coverflow-checks=yes']
    for path in sorted(paths):
        args+=['-L',f'dependency={path}']
    for name in ['exact_game_'+c for c in crates]+['libm']:
        args+=['--extern',f'{name}={libs[name]}']
    return args

def artifacts(data):
    for line in data.splitlines():
        if line.startswith('{'):
            event=json.loads(line)
            if event.get('reason')=='compiler-artifact':
                yield event

def rust():
    args=rust_args()
    os.environ['PLAYTEST']=str(game/'playtest')
    src=game/"playtest/src"
    search=(game/"replay/src/search.rs").read_text()
    (work/"changed.rs").write_text(search[search.index("pub(crate) fn changed_frames"):])
    stream=(src/"stdio.rs").read_text()
    (work/"difference.rs").write_text(stream[stream.index("fn input_difference("):].split("impl<G: Game")[0])
    (work/"pack.rs").write_text(Path("oracle/adapter/search.rs").read_text().split("struct Delta")[0])
    scene=(src.parent/"tests/stdio_and_interop.rs").read_text().split("#[test]")[0]
    (work/"pixel.rs").write_text(scene[scene.index("use exact_game_core"):])
    obs=(src/'session/observe.rs').read_text()
    holding=obs[obs.index("        let mut held_actions"):obs.index("        let checkpoints:")].replace('self.sim.holding()', 'events')
    selection=obs[obs.index("                if let Some(ref want)"):obs.index("                snap\n")]
    (work/'selection.rs').write_text('fn held(events:Vec<InputEvent>)->Vec<(u8,String)>{'+holding+'held_actions}\n'
        +'fn select(mut snap:LookSnapshot,filter:&LookFilter)->LookSnapshot{'+selection+'snap}\n'
        +obs[obs.index('fn compute_facts_delta'):])
    (work/"render.rs").write_text("pub(super) fn encode_advance_with_observe"+(src/"json/encode.rs").read_text().split("pub(super) fn encode_advance_with_observe")[1].split("pub(super) fn format_ok")[0]+"fn encode_stop_reason"+(src/"json/encode.rs").read_text().split("fn encode_stop_reason")[1])
    (work/"envelope.rs").write_text("pub(super) fn format_error("+(src/"json/encode.rs").read_text().split("pub(super) fn format_error(")[1].split("pub(super) fn encode_json_scalar")[0])
    (work/'quote.rs').write_text('pub(super) fn quote('+(src/'json/encode.rs').read_text().split('pub(super) fn quote(')[1])
    lines=[]
    for f in [src/'session_tests.rs',*sorted((src.parent/'tests').glob('*.rs'))]:
        for x in re.findall(r'r#"(\{[^\n]*?\})"#',f.read_text()):
            if '"op"' in x and '{{' not in x:
                lines.append(x)
    (work/'lines.txt').write_text('\n'.join(lines))
    (work/"game.rs").write_text((src/"session_tests.rs").read_text().split("struct StubLookProvider")[0])
    (work/"flick.rs").write_text("pub(crate) fn resolve_flick_params"+(src/"gestures.rs").read_text().split("pub(crate) fn resolve_flick_params")[1].split("impl<G:")[0])
    snap=(src/"session_tests.rs").read_text().split("fn seeded_looks_actionability")[1].split("{",1)[1].split("let mut s = new_session()")[0]
    (work/"snapshot.rs").write_text("{"+snap+"snap}")
    (work/"actionability.rs").write_text((src/"actionability.rs").read_text().split("\n",1)[1])
    args+=["--cfg","stock"]
    os.environ['CARGO_PKG_NAME']='exact-game-playtest'
    if bench:
        args+=['-L',work,'-lstatic=pt']
        shutil.copy('oracle/bench.rs',work)
    run(*args,work/'bench.rs' if bench else here/'oracle/stock.rs','-o',work/'stock',cwd=game)
    return run(work/'stock')

def generated():
    src=work/'native-src'
    args=rust_args()
    run('rustc','--crate-type=rlib','--edition=2021','--crate-name=pt','-O',
        work/'fast.rs','-L',f'native={work}','-lstatic=pt','-o',work/'libfastpt.rlib',cwd=game)
    args+=['-L',f'dependency={work}','--extern',f'pt={work}/libfastpt.rlib']
    run(*args,'--crate-type=rlib','--crate-name=ported',src/'lib.rs','-o',work/'libported.rlib',cwd=game)
    args+=['--extern',f'ported={work}/libported.rlib']
    run(*args,here/'oracle/generated.rs','-o',work/'generated',cwd=game)
    data=run(work/'generated')
    print(data,flush=True)
    stats=json.loads(data)
    assert min(stats['calls'].values())>=1000000
    report['generated']=stats

def live_vectors(committed, ordered_zero):
    # Both profiles run on every K backend. For the live differential,
    # select the full set of expected Rust results before comparing bytes.
    lines=committed.splitlines(keepends=True)
    x86=[line for line in lines if line.startswith("owners ")]
    arm=[line[3:] for line in lines if line.startswith("armowners ")]
    assert len(x86)==len(arm)>0
    for first,second in zip(x86,arm):
        a,b=[bytes.fromhex(line.split()[1]) for line in (first,second)]
        start=4+int.from_bytes(a[:4],"little")
        assert a[:start]==b[:start] and len(a)==len(b)
        for i in range(start,len(a),4):
            x,y=struct.unpack_from('<I',a,i)[0],struct.unpack_from('<I',b,i)[0]
            assert x==y or {x,y}=={0,0x80000000}
    answers=iter(arm if ordered_zero else x86)
    return ''.join(next(answers) if line.startswith("owners ") else line
                   for line in lines if not line.startswith("armowners "))

def tests(raw):
    groups=collections.defaultdict(list)
    for line in raw.splitlines():
        name, data=line.split()
        groups[name].append(bytes.fromhex(data))
    report['vectors']={k:len(v) for k,v in groups.items()}
    report['vectors_sha256']=hashlib.sha256(raw.encode()).hexdigest()
    result=collections.defaultdict(str)
    for name,rows in groups.items():
        for i in range(0,len(rows),24):
            batch=rows[i:i+24]
            buf=b''.join(struct.pack('<I',len(row))+row for row in batch)
            literal=''.join(f'\\x{b:02x}' for b in buf)
            result[name]+=f'''
@export_abi
pub fn test_pt_{name}_{i}() -> bool:
	let v=b"{literal}"
	var p: u32=0
	for j in 0..<{len(batch)}:
		let n=v.read_u32_le(p)
		let data=v.tail(p+4)
		if not pt_check_{name}(data.take(n)): return false
		p=p+4+n
	return p==v.len
'''
    return result

def integrated():
    from adapter.overlay import overlay
    tree=work/'overlay'
    tree.mkdir()
    for path in root.iterdir():
        if path.name=='game':
            shutil.copytree(path,tree/'game',symlinks=True,ignore=shutil.ignore_patterns('target'))
        else:
            (tree/path.name).symlink_to(path)
    copy=tree/'game'
    overlay(copy/'playtest/src')
    from cases import check_sites
    check_sites(copy/'playtest/src')
    for path in ['playtest/tests','playtest/src/session_tests.rs','fixtures/drift']:
        run('diff','-r',game/path,copy/path)
    # Counters outside the test and library sources tie runtime K calls
    # to the name of the unmodified Rust test that made each call.
    binding=work/'abi/pt.rs'
    code=re.sub(r'(?m)^pub fn ((?:base|pt|idp|gr|gd)_\w+)\(.*?\{\s*$',
                lambda m:m[0]+'\n    if crate::trace("'+m[1]+'") { return Err(LaserError::Fail(u32::MAX)); }',binding.read_text())
    from outputs import instrument
    binding.write_text(instrument(code)+"""
fn trace(name:&'static str) -> bool {
    use std::io::Write;
    thread_local! {
        static SEEN:std::cell::RefCell<std::collections::BTreeSet<&'static str>>=Default::default();
    }
    if SEEN.with(|set|set.borrow_mut().insert(name)){
        let mut f=std::fs::OpenOptions::new().create(true).append(true)
            .open(std::env::var_os("PT_TRACE").unwrap()).unwrap();
        let entry=format!("{} {}\\n",std::thread::current().name().unwrap_or("?"),name);
        f.write_all(entry.as_bytes()).unwrap();
    }
    std::env::var("PT_SKIP").as_deref()==Ok(name)
}
""")
    run('rustc','--crate-type=rlib','--edition=2021','--crate-name=pt','-O',
        work/'abi/pt.rs','-L',f'native={work}','-lstatic=pt','-o',work/'libpt.rlib',cwd=game)
    flags=f'-Ldependency={work} --extern pt={work}/libpt.rlib'
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/'target'),RUSTFLAGS=flags,RUSTDOCFLAGS=flags)
    counts={}
    rejected={}
    env.pop("PT_SKIP",None)
    env.pop("PT_ALTER",None)
    env.pop("PT_DISCARD",None)
    for crate in ['exact-game-playtest','exact-game-drift']:
        env["PT_TRACE"]=str(work/(crate+'.calls'))
        result=run('cargo','test','--offline','--locked','-p',crate,cwd=copy,env=env)
        (work/(crate+'.log')).write_text(result)
        counts[crate]=sum(map(int,re.findall(r'test result: ok. (\d+) passed',result)))
        print(crate, counts[crate],flush=True)
        assert counts[crate]>0
        reached=collections.defaultdict(list)
        for line in (work/(crate+'.calls')).read_text().splitlines():
            case,fn=line.split()
            reached[case].append(fn)
        cases=set(re.findall(r'(?m)^test (\S+) \.\.\. ok$',result))
        assert len(cases)==counts[crate],cases
        if crate=='exact-game-playtest':
            assert not cases-set(reached),cases-set(reached)
        else:
            assert cases.intersection(reached)
        # Reuse the same harness executable for every injected early return.
        built=run('cargo','test','--offline','--locked','--no-run','--message-format=json',
                  '-p',crate,cwd=copy,env=env)
        executables={}
        for event in artifacts(built):
            binary=event.get('executable')
            if binary and event['profile']['test']:
                for line in run(binary,'--list',cwd=copy,env=env).splitlines():
                    if line.endswith(': test'):
                        executables[line[:-6]]=binary
        for case in sorted(cases):
            for fn in sorted(set(reached[case])-rejected.keys()):
                failure=run(executables[case],'--exact',case,cwd=copy/'playtest' if crate.endswith('playtest') else copy/'fixtures/drift',
                            env=dict(env,PT_SKIP=fn,PT_TRACE=str(work/'skip.calls')),negative=True)
                assert 'test result: FAILED' in failure and 'Fail(4294967295)' in failure,(fn,failure[-1000:])
                rejected[fn]=case
        report['rungs'].setdefault(3,{})[crate]=dict(passed=counts[crate],
            runtime={c:sorted(set(reached[c])) for c in sorted(cases)})
    report['skip_rejected']=rejected
    from cases import compare
    traces,report['quote_bypass'],report['output_rejected']=compare(run,work,game,copy,env,report["rungs"][3]["exact-game-playtest"]["runtime"],rejected,artifacts,rust_args)
    report['provider']=traces.pop('provider_reset_and_sync')
    report['supplemental']=traces.pop('supplemental_wire_cases')
    report["traces"]=traces
    print("traced calls",sum(r["calls"] for r in traces.values()),flush=True)


def focus(src, family):
    # Keep private callees in source order. The unmutated test above always
    # runs on the complete library, including the vendored modules.
    pieces=re.split(r'(?m)(?=^(?:@export_abi\n)?(?:pub )?fn \w+\(|^(?:record|const|sum) )',src.replace('@export_abi\n',''))
    ids={}
    roots=[]
    for i,part in enumerate(pieces):
        m=re.match(r'(?:pub )?fn (\w+)\(',part)
        if m:
            ids[m[1]]=i
            if m[1].startswith('test_pt_'+family+'_'):roots.append(i)
        elif not part.startswith('const BASE_PAIRS:') and not part.startswith('const BASE_CONTEXT:'):
            roots.append(i)
    active=set()
    while roots:
        i=roots.pop()
        if i in active:continue
        active.add(i)
        for name in re.findall(r'\b(\w+)\(',pieces[i]):
            if name in ids:roots.append(ids[name])
    return ''.join(pieces[i] for i in sorted(active))
def inventory(suite):
    # This is static reachability. Binding coverage comes from the live
    # traces and the failed skip experiments, never from this graph.
    calls={name:set(re.findall(r"\b(\w+)\(", text)) for name,text in
           re.findall(r"^(?:pub )?fn (\w+)\((.*?)(?=^(?:pub )?fn |\Z)",suite,re.M|re.S)}
    local={name for path in here.glob("*.lsrk") for name in
           re.findall(r"^(?:pub )?fn (\w+)\(",path.read_text(),re.M)}
    def reached(roots):
        seen=set()
        todo=list(roots)
        while todo:
            name=todo.pop()
            if name in seen:
                continue
            seen.add(name)
            todo.extend(calls.get(name,set())-seen)
        assert not local-seen, sorted(local-seen)
        return len(local & seen)
    report["reachable"]=dict(local=len(local),
        replay=reached(name for name in calls if name.startswith("test_pt_")),
        adapter=reached(report["skip_rejected"]))
    with open("coverage.csv") as f:
        rows=list(csv.DictReader(f))
    files={p.relative_to(root).as_posix() for folder in ("src","tests")
           for p in (game/"playtest"/folder).rglob("*.rs")}
    assert len(files)==len(rows) and files=={r["rust_path"] for r in rows}
    counts=collections.Counter()
    for r in rows:
        path=root/r["rust_path"]
        lines=path.read_bytes().count(b"\n")
        assert int(r["rust_lines"])==lines,path
        assert r["kind"]!="test" or r["status"]=="replayed",path
        assert all(Path(k).exists() for k in r["k_paths"].split()),path
        counts[r["status"]]+=lines
    report["coverage"]=dict(files=len(rows),lines=counts)

def main():
    report["vendor"]=verify_vendor()
    assert report["compiler"], 'set LASER_PIN to the compiler commit'
    report["rustc"]=run("rustc","--version",cwd=game).strip()
    assert report["rustc"].split()[1]==os.environ["RUSTUP_TOOLCHAIN"]
    from adapter.overlay import overlay
    from cases import check_sites,required
    native=work/'native-src'
    shutil.copytree(game/'playtest/src',native)
    overlay(native)
    report['bindings']=dict(sites=check_sites(native),required=sorted(required()))
    body=joined()
    src=work/'pt.lsrk'
    src.write_text(body)
    report["library_sha256"]=hashlib.sha256(body.encode()).hexdigest()
    stats={}
    for arch in ['native64','wasm32']:
        v=json.loads(run(laser,'verify',src,'--lean','--target='+arch,'--json'))
        assert v['ok'] and v['certify_ok']
        approved=v['lean_approved_sites']
        stats[arch]=dict(approved=approved,residual=v['lean_total_sites']-approved)
    report['rungs'][1]=stats
    print(stats,flush=True)
    run(laser,'build',src,'--lean','--release','--emit-abi',work/'abi','--static-lib',work/'libpt.a')
    raw=rust()
    if bench:
        print(raw,end='')
        (work/'bench.csv').write_text(raw)
        memory=['arm,checksum,peak_rss_kib']
        for arm in ['rust','k']:
            with (work/(arm+'.checksum')).open('wb') as out:
                pid=os.posix_spawn(str(work/'stock'),[str(work/'stock'),arm],os.environ,
                                   file_actions=[(os.POSIX_SPAWN_DUP2,out.fileno(),1)])
                _,status,usage=os.wait4(pid,0)
                assert status==0
            checksum=(work/(arm+'.checksum')).read_text().strip()
            rss=usage.ru_maxrss//1024 if sys.platform=='darwin' else usage.ru_maxrss
            memory.append(f'{arm},{checksum},{rss}')
        print('\n'.join(memory))
        (work/'memory.csv').write_text('\n'.join(memory)+'\n')
        return
    (work/'vectors.txt').write_text(raw)
    committed=Path('oracle/vectors.txt').read_text()
    host=run('rustc','-vV',cwd=game)
    target_host=re.search(r'^host: (.+)$',host,re.M)[1]
    expected=live_vectors(committed,target_host.startswith('aarch64-'))
    assert raw==expected, 'Rust vector drift'
    report['stock_vectors']=dict(host=target_host,rows=len(raw.splitlines()),
                                 sha256=hashlib.sha256(raw.encode()).hexdigest())
    groups=tests(committed)
    values=[struct.unpack("<QQQ",bytes.fromhex(line.split()[1])) for line in raw.splitlines() if line.startswith("round ")]
    errors=[abs(a-b) for _,a,b in values if a!=b]
    report["platform_round"]=dict(inputs=len(values), different=len(errors), ulps=errors)
    print(report['vectors'],flush=True)
    replay=Path('oracle/replay.lsrk').read_text()
    suite=work/'suite.lsrk'
    suite.write_text(body+replay+''.join(groups.values()))
    native_total=native_tests(suite)
    run(laser,'build',suite,'--lean','--target=wasm32','--release','--wasm-ld-arg','-zstack-size=1048576','-o',work/'suite.wasm')
    wasm=run('node','oracle/wasm.mjs',work/'suite.wasm')
    print(wasm,flush=True)
    total=suite.read_text().count('pub fn test_')
    assert native_total==total and wasm.startswith(str(total)+' ')
    shutil.copy(work/'abi/pt.rs',work/'fast.rs')
    # The Rust build gets its configured two jobs. Each K loop is serial.
    with ThreadPoolExecutor(max_workers=2) as pool:
        comparison=pool.submit(integrated)
        independent=pool.submit(audit,body)
        mutations(body,replay,groups,total,wasm)
        independent.result()
        comparison.result()
    inventory(suite.read_text())

def audit(body):
    generated()
    guard=work/'guard.lsrk'
    guard.write_text(focus(joined(['gd_fields'])+Path('oracle/audit.lsrk').read_text(),'guard'))
    total=guard.read_text().count("pub fn test_")
    assert total>0 and native_tests(guard)==total
    wasm=work/'guard.wasm'
    run(laser,'build',guard,'--lean','--target=wasm32','--release','-o',wasm)
    assert run('node','oracle/wasm.mjs',wasm).startswith(f'{total} ')
    result=run('python3','-B','oracle/audit.py')
    print(result.splitlines()[-1],flush=True)
    table=(work/'independent.tsv').read_bytes()
    report['independent']=dict(guard=total,guard_wasm=total,seed=1,per_file=4,
        refused=table.count(b'\trefused\t'),sha256=hashlib.sha256(table).hexdigest())

def mutations(body,replay,groups,total,wasm):
    killed=[]
    for line in Path('oracle/mutations.tsv').read_text().splitlines():
        family,old,new=line.split('\t')
        old,new=(v.replace(r'\n\t','\n\t') for v in (old,new))
        assert body.count(old)==1,old
        mutant=work/'mutant.lsrk'
        mutant.write_text(focus(body.replace(old,new)+replay+groups[family],family))
        native_tests(mutant,family)
        killed.append(line)
        if len(killed)%25==0:print("mutations checked",len(killed),flush=True)
    report['rungs'][2]=dict(tests=total,wasm=wasm.strip(),
                            vectors=sum(report['vectors'].values()),mutations=killed)
    print('mutations refused',len(killed),flush=True)

if __name__ == "__main__":
    try:
        main()
        assert report['binary_sha256']==hashlib.sha256(Path(laser).read_bytes()).hexdigest(), "compiler changed during check"
        if pin.exists():
            assert report['compiler']==pin.read_text().strip(), "compiler pin changed during check"
        report['passed']=True
    finally:
        if not bench:
            for index,entry in enumerate(report['commands']):
                entry['rung']=1 if index<4 else 3 if '/overlay' in entry['cwd'] or entry['cmd'].startswith(('diff ', 'rustc --crate-type=rlib')) else 2
            report['counts']={i:sum(c['rung']==i for c in report['commands']) for i in [1,2,3]}
            (work/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
