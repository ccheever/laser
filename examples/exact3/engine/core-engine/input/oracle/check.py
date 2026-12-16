from providers import native,scene
import mutate,link,sweep
from concurrent.futures import ThreadPoolExecutor
import os,sys,platform,hashlib,subprocess,re,shutil,json,resource,csv,tempfile
from pathlib import Path as P
from cases import replay,gesture_inputs,domains,domain_tests,captures

laser=os.environ['LASER']
work=P(os.environ['TMPDIR']).resolve()
tree=P(os.environ.get('RUST_TREE','.')).resolve()
abi=work/'abi'
src=work/'input.lsrk'
flags='--cfg exact_native --cfg exact_typography --cfg exact_tier2_text --cfg exact_host_appkit'
report=dict(host=platform.platform(),exact3=os.environ['EXACT3_PIN'],compiler=os.environ['K_PIN'],rungs={},passed=False)
stage={}
def run(*cmd,cwd=None,negative=False,env=None):
    command=' '.join(map(str,cmd)).replace(str(work)+'/','').replace(laser,'laser').replace(str(tree),'$RUST_TREE')
    if cmd[0]=='rustc' and '-L' in cmd: command=command.split(' -L dependency=')[0]+(' [Cargo artifact paths]' if 'dependency=' in command else '')
    print(command,flush=True)
    stage.setdefault('commands',[]).append(command)
    p=subprocess.run(cmd,cwd=cwd,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if negative:
        if (p.returncode or 'CE_FAULTS' in os.environ) and '--json' in cmd: return p.stdout
    elif p.returncode==0: return p.stdout
    raise RuntimeError(f'{command} exit {p.returncode}\n{p.stdout[-2800:]}')

def build():
    latest=max(p for p in P('../../../base/snapshot').iterdir() if p.name.isdigit())
    for file in sorted(P('vendor/base/006').rglob('*.lsrk')):
        assert file.read_bytes()==(latest/file.relative_to('vendor/base/006')).read_bytes()
        print(file,'matches',latest)
    stage['base']=latest.name
    stage['scene']={}
    for file in sorted(P('vendor/scene').glob('*.lsrk')):
        upstream=P('../../../scene')/file.name
        if upstream.exists(): assert file.read_bytes()==upstream.read_bytes()
        stage['scene'][file.name]=hashlib.sha256(file.read_bytes()).hexdigest()
    stage['laser']=run(laser,'--version').strip()
    assert report['compiler'] in stage['laser']
    src.write_text(production()+native()+scene())
    report['source_sha256']=hashlib.sha256(src.read_bytes()).hexdigest()
    if 'record' not in sys.argv:
        prior=json.loads(P('evidence.json').read_text())
        receiver=prior['rungs']['2']['receiver']
        for field in ('source_sha256','compiler','exact3'):
            assert prior[field]==receiver[field]==report[field],f'stale {field}, regenerate with ./check.sh record'
    abi.mkdir(exist_ok=True)
    link.build_owners(work,abi,run,laser)
    for arch in ['native64','wasm32']:
        args=['-o',work/'input.wasm'] if arch=='wasm32' else ['--emit-abi',abi,'--static-lib',abi/'libinput.a']
        log=run(laser,'build',src,'--lean','--target='+arch,'--release',*args)
        data=json.loads(run(laser,"verify",src,"--lean","--target="+arch,"--json"))
        assert data["ok"] and data["lean_certify_ok"]
        approved,total=data["lean_approved_sites"],data["lean_total_sites"]
        residual=total-approved
        assert approved+residual==total
        stage[arch]=dict(approved=approved,residual=residual)

def production():
    return link.linked(P("join.list").read_text().splitlines())

def checked(path,negative=False,fault=False):
    data=json.loads(run(laser,'test',path,'--json',negative=negative))
    assert data['test_report_version']==2
    entry,=data['entries']
    assert P(entry['path']).resolve()==path.resolve()
    if fault and entry['status']=='rejected':
        text=path.read_text()
        # K requires a function parameter to be invoked in its body. A fault that
        # removes the only call (if accept(op) -> if true/false) is not a program.
        unused=set(re.findall(r'\[LSR0105\] invoke operation `(\w+)` in the body',entry['error']))
        if unused and all(re.search(rf'\b{u}:fn\(',text) for u in unused) and \
                not re.sub(r'\[LSR0105\] invoke operation `\w+` in the body','',entry['error']).strip():
            return 'syntax'
        # kmutate exchanges '<' for '<=' even in the '..<' loop token.
        assert '..<=' in text and 'exclusive upper bound' in entry['error'],entry
        return 'syntax'
    assert not data['entry_errors'] and entry['status']=='complete',str(data)[-1200:]
    cases=entry['tests']
    expected=re.findall(r'^pub fn (test_ce_\w+)\(',path.read_text(),re.M)
    assert expected and sorted(t['name'] for t in cases)==sorted(expected)
    assert not entry['fuel_exhausted']
    if fault and data['ok'] and all(t['status']=='passed' for t in cases): return 'survived'
    if negative:
        assert not data['ok'] and any(t['status']=='failed' for t in cases)
    else:
        assert data['ok'] and all(t['status']=='passed' for t in cases)
    return len(cases)

def oracle(cargo):
    libs={}
    for line in cargo.splitlines():
        if line.startswith('{'):
            event=json.loads(line)
            for path in event.get('filenames',[]):
                if path.endswith(('.rlib','.so','.dylib')): libs[event['target']['name']]=P(path)
    body=(tree/'engine/core-engine/src/gesture_commit.rs').read_text()
    (work/'parser.rs').write_text(body[body.index('pub(super) fn parse_core_gesture_commit'):body.index('#[cfg(test)]')])
    (work/'cases.tsv').write_text(gesture_inputs(tree))
    shutil.copy('oracle/gesture.rs',work)
    shutil.copy('oracle/large.rs',work)
    domains(tree,work)
    shutil.copy('oracle/domains.rs',work)
    args=[]
    for parent in sorted(set(p.parent for p in libs.values())):
        args+=['-L','dependency='+str(parent)]
    for name in ['exact_core_engine','exact_plan','exact_scene','exact_engine_api']:
        args+=['--extern',name+'='+str(libs[name])]
    run('rustc','--edition=2021','-O','--cfg','exact_host_appkit','gesture.rs','-L','abi','-lstatic=input',*args,cwd=work)
    import command_probe
    stage["command_packets"]=command_probe.exercise(tree,work,libs,run)
    return work/'gesture'

def scroll_bits():
    source=(tree/'engine/core-engine/src/input_scroll.rs').read_text()
    start=source.index('        let apply = |old, max|')
    stop=source.index('        if const { SELECT & exact_core_plan::WINDOWS',start)
    (work/'motion.rs').write_text('fn stock_motion(motion:ScrollMotion,old:f64,limit:f64)->f64{\n'+source[start:stop]+'apply(old,limit)\n}\n')
    shutil.copy('oracle/scroll_bits.rs',work)
    run('rustc','--edition=2021','-O','scroll_bits.rs','-L','abi','-lstatic=input',cwd=work)
    count=int(run(work/'scroll_bits',cwd=work))
    assert count==1000000
    stage['scroll_bits']=count
    shutil.copy('oracle/projection.rs',work)
    run('rustc','--edition=2021','-O','projection.rs','-L','abi','-lstatic=input',cwd=work)
    count=int(run(work/'projection',cwd=work))
    assert count==1000000
    stage['projection_model']=count
    # PublicationState.covered_headers against the pinned BTreeSet<SlotId> rules.
    shutil.copy('oracle/headers.rs',work)
    run('rustc','--edition=2021','-O','headers.rs','-L','abi','-lstatic=input',cwd=work)
    steps,published,changed,left,refused=map(int,run(work/'headers',cwd=work).split())
    assert steps==1000000 and changed and left and refused
    stage['covered_headers_model']=dict(steps=steps,published=published,changed=changed,left=left,refused=refused)
    carried=(tree/'engine/core-engine/src/carried.rs').read_text()
    start=carried.index('pub(super) fn sanitize_range_value')
    end=carried.index('\n}',start)+2
    (work/'sanitize.rs').write_text(carried[start:end])
    shutil.copy('../fields/oracle/adapter/zero.rs',work)
    shutil.copy('oracle/controls.rs',work)
    run('rustc','--edition=2021','-O','controls.rs','-L','abi','-lstatic=input',cwd=work)
    count=int(run(work/'controls',cwd=work))
    assert count==1000000
    stage['controls']=count

def replay_source():
    return production()+native()+scene()+replay(P('oracle/gesture.tsv').read_text())+domain_tests(P('oracle/domains.tsv').read_text())+captures(P('oracle/traces.tsv').read_text())+P('oracle/private.lsrk').read_text()+P('oracle/boundaries.lsrk').read_text()

def test():
    probe=work/'test.lsrk'
    code=replay_source()
    probe.write_text(code)
    n=checked(probe)
    stage.update(tests=n,arms=['native -O3','forced checks ASan/UBSan','Pilot'])
    wasm=work/'test.wasm'
    run(laser,'build',probe,'--lean','--target=wasm32','--release','-o',wasm)
    stage['wasm']=int(run('node','../oracle/wasm_test.js',wasm))
    assert n==stage['wasm']
    stage['refused']=[]
    for line in P('oracle/mutations.tsv').read_text().splitlines():
        old,new=line.split('\t')
        assert code.count(old)==1,old
        mutant=work/'mutant.lsrk'
        change={k for k,v in mutate.definitions(code).items() if old in v}
        probe_code=mutate.slice_for(code,change)
        assert old in probe_code,old
        mutant.write_text(probe_code.replace(old,new))
        checked(mutant,negative=True)
        stage['refused'].append(line)

def main(pool):
    global stage
    if 'mutate' in sys.argv:
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            path=P(tmp)/'mutation.lsrk'
            subset=mutate.mutant(replay_source(),P(os.environ['CE_HOME']),os.environ['CE_SOURCE'])
            if not subset: return
            path.write_text(subset)
            if 'CE_FAULTS' in os.environ and P(os.environ['CE_SOURCE']).read_bytes()!=(P(os.environ['CE_HOME'])/'input'/os.environ['CE_SOURCE']).read_bytes():
                try:
                    outcome=checked(path,negative=True,fault=True)
                except Exception as e:
                    # Make the harness fault visible to the parent as well.
                    P(os.environ['CE_FAULTS'],'error.txt').write_text(str(e))
                    raise
                if outcome=='survived': return
                suffix='.syntax' if outcome=='syntax' else '.failed'
                with tempfile.NamedTemporaryFile(dir=os.environ['CE_FAULTS'],suffix=suffix,delete=False): pass
                sys.exit(1)
            checked(path)
        return
    stage=report['rungs'][1]={}
    build()
    if 'k' not in sys.argv and 'bench' not in sys.argv:
        files=list(sweep.implementations())
        refresh=set(sys.argv[2:]) if sys.argv[1:2]==['record'] else set()
        assert refresh<={p.name for p in files}
        sweeps={p.name:pool.submit(sweep.replay,p,p.name in refresh) for p in files}
    stage=report['rungs'][2]={}
    if 'k' not in sys.argv:
        assert 'RUST_TREE' in os.environ
        report['rustc']=run('rustc','--version').strip()
        for row in csv.DictReader(open('coverage.csv')):
            assert (tree/row['rust_path']).read_bytes().count(b'\n')==int(row['rust_lines'])
        stage['RUSTFLAGS']=flags
        cargo=run('cargo','build','--offline','--locked','--target-dir',work/'reference','-p','exact-core-engine','--message-format=json',cwd=tree,env=dict(os.environ,RUSTFLAGS=flags))
        exe=oracle(cargo)
        if 'bench' in sys.argv:
            script='import subprocess,resource,sys;subprocess.run(["./gesture","bench"],check=True);print("combined peak RSS",resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss,"bytes" if sys.platform=="darwin" else "KiB")'
            print('calls rust_ns k_ns checksum')
            print(run(sys.executable,'-c',script,cwd=work))
            return
        stage['large_gestures']=int(run(exe,'large',cwd=work).splitlines()[-1])
        assert stage['large_gestures']==6
        scroll_bits()
        vectors=run(exe)
        path=P('oracle/gesture.tsv')
        if 'record' in sys.argv: path.write_text(vectors)
        assert vectors==path.read_text()
        stage['vectors']=len(vectors.splitlines())
        count,valid,invalid=map(int,run(exe,'campaign').split())
        assert count>=1000000 and valid and invalid
        stage['gesture']=dict(compared=count,accepted=valid,invalid_utf8=invalid)
        values=run(exe,'domains')
        path=P('oracle/domains.tsv')
        if 'record' in sys.argv: path.write_text(values)
        assert path.read_text()==values
        stage['domain_vectors']=len(values.splitlines())
        n,invalid,*hits=map(int,run(exe,'mixed').split())
        assert n>=1000000 and invalid and len(hits)==5 and min(hits)>0
        stage['mixed']=dict(per_entry=n,invalid_utf8=invalid,accepted=dict(zip(['scroll','size','scheme','password','reorder'],hits)))
        import integrate
        integrate.harvest(tree,work,flags,stage,'record' in sys.argv)
    test()
    report.update(verified_rung=2)
    if 'k' in sys.argv: return
    stock=stage['stock_native']
    stage=report['rungs'][3]={}
    integrate.exercise(tree,work,flags,abi,stage)
    assert stage['native_targets']==stock
    if stock['exit']:
        # Both stock failures come from the pinned contract compiler (format-7 constructs).
        assert sorted(stock['failures'])==['captured_shown_image_load_event_dispatches_action_and_rejects_stale_generation',
            'dialog_sheet_heights_and_grabber_follow_closed_bindings'],stock['failures']
        assert 'navigationDetent' in stock['diagnostics'] and 'handlers.event.error' in stock['diagnostics']
    integrate.bypass(work,flags,stage)
    import entry
    report['rungs'][2]['entry_checks']=entry.exercise(replay_source(),work/'tree',work)
    assert src.read_text()==production()+native()+scene(), 'joined source changed during check'
    assert (work/'test.lsrk').read_text()==replay_source(), 'test source changed during check'
    report['rungs'][2]['replay_sha256']=hashlib.sha256((work/'test.lsrk').read_bytes()).hexdigest()
    report['rungs'][2]['sweeps']={p:f.result() for p,f in sweeps.items()}
    report.update(passed=stage['passed'])
    if not stage['passed']:
        print('Rung 3 blocked. See stock_contract and stock_native diagnostics.')


if __name__=='__main__':
    with ThreadPoolExecutor(max_workers=2) as pool:
        main(pool)
    if not set(sys.argv)&{'bench','k','mutate'}:
        data=work/'result.json'
        data.write_text(json.dumps(report,indent=2)+'\n')
        subprocess.run([sys.executable,'-B','oracle/receiver.py',data],check=True)
        P('evidence.json').write_bytes(data.read_bytes())
