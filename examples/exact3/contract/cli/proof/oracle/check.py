import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path
from build import libraries
from join import join
from boundary import checked
from replay import vectors, packed, unpack
from queries import stage_queries,event_case
from cases import cases
from mutations import audit, semantic
from concurrent.futures import ThreadPoolExecutor

root=Path.cwd()
work=Path(os.environ['TMPDIR']).resolve()
tree=Path(os.environ['RUST_TREE']).resolve()
laser=os.environ['LASER']
commands=[]
evidence=dict(failed_steps=[],host=platform.platform(),compiler_pin=os.environ['K_PIN'],exact3_pin=os.environ['EXACT3_PIN'],commands=commands)
record='--record' in sys.argv
bench='bench' in sys.argv

def clean(s):
    for name,val in [(laser,'$LASER'),(work,'$WORK'),(tree,'$RUST_TREE'),(root,'$PROOF')]:
        s=s.replace(str(name),val)
    return s

def run(rung,name,args,refuse=False):
    cmd=clean(' '.join(map(str,args)))
    if len(cmd)>400 and args[0]=="rustc": cmd="rustc --edition=2024 -O -Cpanic=abort <cargo-artifact-paths> "+" ".join(args[args.index(next(a for a in args if a.endswith(".rs"))):])
    entry=dict(rung=rung,name=name,command=cmd)
    commands.append(entry)
    print(name,flush=True)
    result=subprocess.run(args,cwd=work,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/(name+'.log')).write_bytes(result.stdout)
    s=result.stdout.decode(errors='replace')
    entry['code']=result.returncode
    if m:=re.search(r'LEAN (?:CHECKED \(.*?ms, )?(\d+)/(\d+)',s):
        entry.update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    if '--json' in args and s.startswith('{'):
        data=json.loads(s)
        for key in ('passed','failed','arms','fuel_exhausted'):
            if key in data: entry[key]=data[key]
        # An entry error or an invalidated native run leaves failed at 0.
        # A refused fault must be a wrong result in a completed run.
        states=[(e['path'],e['status']) for e in data['entries']]
        assert data['test_report_version']==2 and data['entry_errors']==0 and states==[(args[2],'complete')],s[-900:]
        assert data['ok']==(not refuse) and data['ok']==(result.returncode==0),s[-900:]
    if refuse:
        assert result.returncode!=0 and entry.get('failed',0)>0 and not entry['fuel_exhausted'],s[-900:]
        entry['refused']=True
    elif result.returncode:
        entry['error']=clean(s[-1800:])
        print(entry['error'])
        result.check_returncode()
    return s

def save(name,data):
    target=root/'oracle'/name
    if record: target.write_text(data)
    assert data==target.read_text(),name
    commands[-1]["vectors"]=len(data.splitlines())

def main():
    evidence['rustc_version']=run(1,'rustc',['rustc','--version']).strip()
    published=max(Path('../../../base/snapshot').glob('[0-9][0-9][0-9]'))
    files=sorted(Path('vendor/base').glob('*.lsrk'))
    assert files
    for path in files:
        assert path.read_bytes()==(published/path.name).read_bytes(),path
        print(path.name,published.name)
    evidence['snapshot']=published.name
    evidence['base_files']=[p.name for p in files]
    source=join(root,work)
    run(1,'verify',[laser,'verify','proof.lsrk','--lean'])
    run(1,'native',[laser,'build','proof.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libproof.a'])
    cmd,rustc=libraries(tree,work)
    commands.append(dict(rung=2,name='unmodified crate',command='CARGO_PROFILE_RELEASE_LTO=false '+' '.join(cmd),code=0))
    for f in ['generated.rs','harvest.rs','bench.rs','compare.rs','negative.rs']:
        shutil.copy(root/'oracle'/f,work)
    shutil.copytree(root/'oracle/adapter',work/'adapter',dirs_exist_ok=True)
    shutil.copy(tree/'contract/cli/tests/it/shared_derives.rs',work)
    if bench:
        run(2,'compile_bench',rustc+['bench.rs','-L','.','-lstatic=proof'])
        print(run(2,'bench',['./bench']))
        return
    run(2,'link_generated',rustc+['generated.rs','-L','.','-lstatic=proof'])
    generated=json.loads(run(2,'generated',['./generated']))
    assert generated['per_entry']>=1_000_000 and generated['invalid_utf8']>0
    commands[-1].update(generated,entries=['cli_string','cli_ty','cli_proof_io','cli_proof_parent'])
    stage_queries(root,work)
    (work/'events.lsrk').write_text(event_case(root,work,(root/'selectors.lsrk').read_text()))
    run(2,'events',[laser,'test','events.lsrk','--json','--pilot-fuel','200000000'])
    assert commands[-1]['passed']==(root/'oracle/events.lsrk').read_text().count('pub fn test_') and not commands[-1]['fuel_exhausted']
    assert set(commands[-1]['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    run(1,'queries',[laser,'build','queries.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libqueries.a'])
    run(2,'link',rustc+['harvest.rs'])
    save('literals.tsv',run(2,'literals',['./harvest']))
    save('types.tsv',run(2,'types',['./harvest','types']))
    save('paths.tsv',run(2,'paths',['./harvest','paths']))
    run(2,'link_compare',rustc+['compare.rs','-L','.','-lstatic=queries','-lstatic=proof'])
    corpus=sorted((tree/'semantics/corpus').rglob('*.contract'))
    sweep=run(2,'sweep',['./compare',*corpus])
    commands[-1]['command']='./compare <all semantics/corpus/**/*.contract>'
    commands[-1]['inputs']=len(corpus)
    commands[-1]['result']=sweep.splitlines()[-1]
    commands[-1]['excluded']=[clean(line) for line in sweep.splitlines()[:-1]]
    # Every exclusion is reviewed. Adding or dropping one fails the check.
    excluded=commands[-1]['excluded']
    assert excluded==(root/'oracle/excluded.txt').read_text().splitlines()
    errors=sum(' Rust ' in line for line in excluded)
    comparisons=4*(len(corpus)-(len(excluded)-errors))-errors
    assert sweep.splitlines()[-1]==f'{comparisons} comparisons, 0 mismatches, {errors} upstream errors'
    for folder in ('inputs','cases'):
        if (work/folder).exists(): shutil.rmtree(work/folder)
        (work/folder).mkdir()
    items,derive_inputs=cases(tree,work,run)
    os.environ['SAVE']='1'
    results=run(2,'checked',['./compare',*items])
    assert results.strip()==f'{4*len(items)} comparisons, 0 mismatches, 0 upstream errors',results[-600:]
    commands[-1].update(inputs=len(items),passed=len(items)*4,shared_derives_inputs=len(derive_inputs),shared_derives_sources=derive_inputs)
    negatives=run(2,'negative',['./compare','--negative'])
    del os.environ['SAVE']
    n_refusals=len(negatives.splitlines())
    assert n_refusals and n_refusals==len(list((work/'cases').glob('refusal*.4.in')))
    commands[-1].update(passed=n_refusals)
    target=root/'oracle/checked.tsv'
    data=packed(work)
    if record: target.write_text(data)
    answers=unpack(work,target.read_text())
    assert unpack(work,data)==answers and len(answers)==4*len(items)+n_refusals
    tests=vectors(root)+checked(work,sorted(answers))
    (work/'replay.lsrk').write_text(source+tests)
    run(2,'replay',[laser,'test','replay.lsrk','--pilot-fuel','200000000','--json'])
    assert commands[-1]['passed']==tests.count('pub fn test_') and not commands[-1]['fuel_exhausted']
    assert set(commands[-1]['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    evidence['tests']=commands[-1]['passed']+next(step['passed'] for step in commands if step['name']=='events')
    evidence['documents']=dict(vectors=len(answers),largest_packet=max(len(p) for p,_ in answers.values()),
                               largest_traversal=max(f.stat().st_size+f.with_suffix('.text').stat().st_size for f in (work/'cases').glob('*.words')))
    print(evidence['tests'],'passed')
    exports=['--wasm-export','laser_cli_proof_render']
    for fn in ['diagnostic','emit_checked','shared_expressions','lean_components']:
        exports+=['--wasm-export','laser_cli_'+('proof_' if fn=='diagnostic' else '')+fn]
    run(2,'wasm_build',[laser,'build','proof.lsrk','--release','--lean','--target=wasm32',*exports,'-o','proof.wasm'])
    wasm=run(2,'wasm',['node',root/'oracle/wasm.js'])
    assert wasm.strip()==f'Wasm vectors {len(answers)}'
    commands[-1]['passed']=len(answers)
    if '--vectors' in sys.argv:
        return
    with ThreadPoolExecutor(max_workers=1) as pool:
        proc=pool.submit(subprocess.run,[sys.executable,'-Bu',root/'oracle/adapter/suite.py'],cwd=work,check=True)
        for fault in semantic(root,work,run):
            commands[-1].update(fault)
        faults=audit(root,work)
        for entry in faults:
            commands.append(entry)
            if entry['code']: evidence['failed_steps'].append(entry['name'])
        proc.result()
    summary=json.loads(clean((work/'integration.json').read_text()))
    evidence['integration']=summary
    evidence['rungs']={'1':True,'2':not evidence['failed_steps'],'3':False}
    for stage in ('stock','adapt'):
        result=summary[stage]
        for key,report in [('suite',result),('focused',result['focused']),('public',result['public']),('hits',result['hits'])]:
            name=stage+'_'+key
            commands.append(dict(rung=3,name=name,**{k:v for k,v in report.items() if k in
                ('command','code','passed','failed','ignored','aborted','count','ok')}))
            if report['code']: evidence['failed_steps'].append(name)
        if result['shared_derives']['missing'] or result['shared_derives']['extra']: evidence['failed_steps'].append(stage+'_shared_derives_inventory')
        if result['public']['count']!=summary['expected_public']: evidence['failed_steps'].append(stage+'_public_count')
    if summary['public_differences']: evidence['failed_steps'].append('public_differences')
    evidence['rungs']['3']=not evidence['failed_steps']
    evidence['finished']=True
    if evidence['failed_steps']:
        print('Failed steps',evidence['failed_steps'])
        raise SystemExit(1)

if __name__=='__main__':
    try: main()
    finally:
        if not bench:
            filename=work/'vectors.json' if '--vectors' in sys.argv else root/'evidence.json'
            filename.write_text(json.dumps(evidence,indent=2)+'\n')
