from pathlib import Path
import limits, replay, stage, command_replay, integration, csv, bypass as probes, documents
import json, os, platform, random, re, shlex, shutil, subprocess, sys, hashlib, turns

root = Path.cwd()
rust = Path(os.environ['RUST_TREE']).resolve()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'vocabulary'
work.mkdir(parents=True, exist_ok=True)
os.environ['TMPDIR'] = str(work)
laser = os.environ['LASER']
bench = sys.argv[1:] == ['bench']
def pin(key, name, path):
    if os.environ.get(key):return os.environ[key]
    if 'KPORT' in os.environ:
        return (Path(os.environ['KPORT']) / name).read_text().strip()
    return os.environ.get(key) or subprocess.check_output(['git','rev-parse','HEAD'],cwd=path,text=True).strip()

report = dict(host=platform.platform(), rustc_version=subprocess.check_output(['rustc','--version'],text=True).strip(),
              compiler_pin=pin('LASER_PIN','compiler-pin',Path(laser).parent),
              exact3_pin=pin('EXACT3_PIN','exact3-pin',rust),rungs={'1':[], '2':[], '3':[]})

def run(rung, *cmd, mutant=False, bypass=False, early=False):
    command = shlex.join([str(x) for x in cmd]).replace(laser,'$LASER').replace(str(root),'$GROUP').replace(str(rust),'$RUST_TREE')
    command=command.replace(str(work.parent),'$CARGO_TARGET_DIR')
    print(command,flush=True)
    r = subprocess.run(cmd, cwd=work, capture_output=True, text=True)
    log = r.stdout + r.stderr
    row = dict(command=command,exit=r.returncode)
    report['rungs'][str(rung)].append(row)
    if m := re.search(r'LEAN (?:CHECKED \(.*?ms, )?(\d+)/(\d+)',log):
        row.update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    if m := re.search(r'(\d+)/(\d+) passed \(Native',log):
        row.update(passed=int(m[1]), tests=int(m[2]))
    if cmd[:2]==(laser,'test') and not mutant and r.returncode==0:
        # Each invocation names one entry. Never count an empty or
        # invalidated entry as a pass, even on an older compiler.
        assert len([a for a in cmd if str(a).endswith('.lsrk')])==1
        assert row.get('passed',0)>0 and row['passed']==row['tests'],row
    if mutant:
        row['refused'] = r.returncode != 0 and 'FAIL test_cli_' in log and 'tests' in row
    if early:
        row['refused']=r.returncode==8 and 'assertion' in log and 'failed' in log
        mutant=True
    if bypass:
        row['refused']=r.returncode==7 and log.count('mismatch ')==2
        mutant=True
    if not (row['refused'] if mutant else r.returncode == 0):
        row['error'] = log[-2000:].replace(str(work),'$WORK')
        raise RuntimeError(row['error'])
    if bench: print(r.stderr)
    return r.stdout

def lit(s):
    return 'b"'+''.join({34:'\\"',92:'\\\\',10:'\\n',9:'\\t',13:'\\r'}.get(b,chr(b) if 32<=b<127 else '\\x%02x'%b) for b in s.encode())+'"'

def frames():
    source = rust/'contract/cli/src'
    if (work/'src').is_symlink(): (work/'src').unlink()
    (work/'src').symlink_to(source)
    shutil.copy(root/'oracle/frames.rs',work)
    names = re.findall(r'^        "([^"]+)" =>', (source/'vocab/frames.rs').read_text(), re.M)
    tests = (source.parent/'tests/it/vocab.rs').read_text()
    names += re.findall(r'vocab\(&\["([A-Za-z]+)"',tests)
    rng = random.Random(1020)
    names += ['', 'ø', 'Navigate'] + [rng.choice(names)+rng.choice('X_-') for _ in range(12)]
    (work/'keys').write_text('\n'.join(dict.fromkeys(names))+'\n')
    args = ['rustc','--edition=2021','-O','frames.rs']
    if bench: args += ['--cfg','bench','-L','.','-lstatic=v']
    run(2,*args)
    vectors = run(2,'./frames')
    path = root/'oracle/frames.tsv'
    if sys.argv[1:] == ['capture']: path.write_text(vectors)
    assert vectors == path.read_text()
    cases = []
    for i,line in enumerate(vectors.splitlines()):
        kind,key,value,size = line.split('\t')
        fn = 'cli_frame_'+('command' if kind=='1' else 'note')
        n = len(value.encode())
        assert n == int(size)
        cases.append(f"""pub fn test_cli_frame_{i}() -> bool:
\tfacets no_gc, fuel
\tvar buf: FixedArray[u8,{max(1,n)}]=fixed_new()
\tif {fn}(name: {lit(key)}, edit dst: buf.as_mut_slice().take_mut({n}))!={n}: return false
\treturn buf.as_slice().eq_at(0,{lit(value)})
""")
    report['frames'] = len(cases)
    for fn in ['cli_frame_note','cli_frame_command']:
        key = 'navigate'
        cases.append(f"""pub fn test_{fn}_bounds() -> bool:
\tfacets no_gc, fuel
\tvar buf: FixedArray[u8,1]=fixed_new()
\tif {fn}(name: b"{key}", edit dst: buf.as_mut_slice())!=-1: return false
\treturn {fn}(name: b"\\xff", edit dst: buf.as_mut_slice())==-2
""")
    return '\n'.join(cases)

def check():
    actual=subprocess.check_output([laser,'--version'],text=True).strip()
    assert 'git='+report['compiler_pin'] in actual,actual
    report['laser_version']=actual
    base=run(1,'python3',root/'../../../base/refresh.py',root/'vendor/base')
    print(base,flush=True)
    report['base']=base.replace(str(root),'$GROUP').splitlines()
    shutil.copy(root/'vendor/base/text.lsrk',work)
    src = '\n'.join((root/path).read_text() for path in ['bytes.lsrk','frames.lsrk'])
    (work/'v.lsrk').write_text(src)
    run(1,laser,'build','v.lsrk','--release','--lean','--static-lib','libv.a','--emit-abi','abi')
    cases = frames()
    if bench:
        os.environ['CARGO_PROFILE_RELEASE_LTO']='false'
        msgs=run(2,'cargo','build','--offline','--locked','--release','--manifest-path',rust/'Cargo.toml','-p','contract','--bin','contract','--message-format=json')
        (work/'build.jsonl').write_text(msgs)
        command_replay.cli(root,work,rust,run,report,True)
        return
    src+='\n'+'\n'.join((root/(name+'.lsrk')).read_text() for name in ['writer','guides','recipes','concepts'])
    (work/'guides_k.lsrk').write_text(src)
    run(1,laser,'build','guides_k.lsrk','--release','--lean','--static-lib','libguides.a','--emit-abi','guidesabi')
    vec=replay.guides(root,work,rust,run,'capture' in sys.argv)
    report['guides']=len(vec.splitlines())
    (work/'guide_tests.lsrk').write_text(src+'\n'+replay.replay(vec,lit))
    run(2,laser,'test','guide_tests.lsrk','--pilot-fuel','200000000')
    selected='\n'.join(line for line in vec.splitlines() if line.split('\t')[1] in ['sensoryFeedback,','every','tabs','haptics','tests.md'])
    faults=[('s[i+1]==32','s[i+1]==33'),('b".md"','b".xx"'),('b"Starter: "','b"starter: "'),('b" (a concept): "','b" (concept): "'),('b"```contract"','b"```Contract"')]
    for old,new in faults:
        assert src.count(old)==1
        (work/'guide_fault.lsrk').write_text(src.replace(old,new)+'\n'+replay.replay(selected,lit))
        run(2,laser,'test','guide_fault.lsrk',mutant=True)
    src=(work/'v.lsrk').read_text()
    (work/'replay.lsrk').write_text(src+'\n'+cases)
    run(2,laser,'test','replay.lsrk')
    for key in ['partition','reload']:
        mutant = src.replace('b"'+key+'"','b"'+key+'!"')
        assert mutant != src
        (work/'fault.lsrk').write_text(mutant+'\n'+cases)
        run(2,laser,'test','fault.lsrk',mutant=True)

    documents.check(root,work,rust,run,report)
    stage.functions(root,work,rust,run,lit,'capture' in sys.argv)
    command_replay.cli(root,work,rust,run,report)
    command_replay.failures(root,work,run)
    limits.check(root,work,run,report)
    probes.check(root,work,rust,run,report)
    turns.check(root,work,run,report)

def mutation_results():
    import mutate
    rows=[]
    report['trial_hashes']={}
    for name in command_replay.order+['compile']:
        _,key=mutate.stage(name)
        assert (mutate.work/(name+'.sha256')).read_text()==key,name
        report['trial_hashes'][name]=key
        with (mutate.work/(name+'.tsv')).open() as f:
            items=list(csv.DictReader(f,delimiter='\t'))
        assert items and all(i['file']==name+'.lsrk' for i in items)
        rows+=items
    for row in rows:row['source']=row['source'][:160]
    report['kmutate']=rows
    report['seeded_faults']=sum(r.get('refused',False) and r['command'].startswith('$LASER test') for r in report['rungs']['2'])
    report['kmutate_command']='./check.sh mutate (kmutate --max 40 per implementation file)'
    equivalent=list(csv.DictReader((root/'mutation-survivors.tsv').open(),delimiter='\t'))
    def key_of(r):return tuple(r[k] for k in ['file','line','was','became'])
    # Counter injection exercises the same source edit at u32::MAX.
    # Keep kmutate's original result visible alongside the focused rerun.
    control=report['offset_control']
    assert any(r['command']=='$LASER test '+control['refused_by'] and r.get('refused') for r in report['rungs']['2'])
    for r in rows:
        if r['result']=='SURVIVED' and key_of(r)==key_of(control):
            r['refused_by']=control['refused_by']
    unknown=[r for r in rows if 'refused_by' not in r if r['result']!='refused' and not (r['result']=='SURVIVED' and any(key_of(r)==key_of(e) for e in equivalent))]
    assert not unknown,unknown

def main():
    global report
    options=sys.argv[1:]
    if options and options[0] not in ('differential','bench','mutate','private','faults','capture','integrate','collect','calls'):
        sys.exit('use ./check.sh [differential|bench|mutate|integrate]')
    if options and options[0] in ('integrate','collect','mutate','private','faults','calls'):
        old=json.loads((root/'evidence.json').read_text())
        for key in ('compiler_pin','exact3_pin','rustc_version','host'):assert report[key]==old[key]
        report=old
    else:
        check()
        if options:return
    if options==['calls']:
        turns.check(root,work,run,report)
        return
    if options==['private']:
        probes.check(root,work,rust,run,report)
        return
    if options==['faults']:
        command_replay.failures(root,work,run)
        return
    if not options or options==['mutate']:
        run(2,'python3',root/'oracle/mutate.py')
        mutation_results()
        if options:return
    if options and options[0]=='collect':
        base=Path(options[1]).resolve()
        mutation_results()
    else:
        base=work.parent.parent/'vocabulary-workspace'
        base.mkdir(exist_ok=True)
        integration.setup(base,rust)
        for phase in ['stock','adapter']:
            for path in base.glob(phase+'-tail*.log'):path.unlink()
            integration.run(base,work,rust,phase)
    if options and options[0]=='collect' and (base/'ordered-1.exit').exists():
        import ordered
        report['ordered_delivery_rerun']=ordered.collect(base)
        report['integration_scope']='Initial full adapter used separate streams. The focused rerun used final per-argument output offsets.'
    if not integration.collect(base,root,report):sys.exit('Stock and adapter diverged. See evidence.json for both suites.')
    if not report['rung3_passed']:print('Matched stock failures. Rung 3 remains blocked.')

if __name__=='__main__':
    try:
        main()
    finally:
        if not bench and report['rungs']['1']:(root/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
