from pathlib import Path
import type_replay,vectors,guards
import deps,stage,sweep,integration
import json,os,platform,shlex,shutil,re,subprocess,sys

root=Path.cwd()
env=os.environ
target=Path(env['CARGO_TARGET_DIR']).resolve()
work=target/(env.get('FE_MUTATION_WORK','fe_mutations') if 'KMUTATE_ROOT' in env else 'forma_emit')
work.mkdir(exist_ok=True,parents=True)
env['TMPDIR']=str(work)
laser=env['LASER']
rust=Path(env.get('RUST_TREE','.')).resolve()
report=dict(host=platform.platform(),compiler_pin=env.get('K_PIN') or env['LASER_PIN'],
            exact3_pin=env['EXACT3_PIN'],rustc_version=subprocess.check_output(['rustc','--version'],text=True).strip(),
            rungs={'1':[],'2':[],'3':[]})
def run(rung,cmd,mutant=False,cwd=work):
    args=list(map(str,cmd))
    testing=args[:2]==[laser,'test']
    if testing: args+=['--json','--native-timeout-ms','3600000']
    label=shlex.join(args).replace(laser,'$LASER').replace(str(root),'$GROUP').replace(str(stage.tree),'$TREE').replace(str(rust),'$RUST_TREE')
    print(label,flush=True)
    result=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    out=result.stdout
    rec=dict(command=label,exit=result.returncode)
    report['rungs'][str(rung)].append(rec)
    if m:=re.search(r'LEAN (\d+)/(\d+)',out):
        rec.update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    if testing:
        try:
            data=json.loads(out)
            [entry]=data['entries']
            assert data['test_report_version']==2 and data['entry_errors']==0
            assert entry['path']==args[2] and entry['status']=='complete' and not entry['error']
            expected=re.findall(r'(?m)^(?:pub )?fn (test_\w+)\(', (cwd/args[2]).read_text())
            assert expected and sorted(expected)==sorted(t['name'] for t in entry['tests'])
            failures=[t['name'] for t in entry['tests'] if t['status']=='failed']
            passed=sum(t['status']=='passed' for t in entry['tests'])
            assert passed+len(failures)==len(expected)
            assert (passed,len(failures))==(data['passed'],data['failed'])
            assert data['ok']==(not failures)==(result.returncode==0)
        except (ValueError,KeyError,AssertionError):
            print(out[-1500:])
            raise
        rec.update(passed=passed,total=len(expected),entry=entry['status'],test_report_version=2)
        if mutant:
            rec['refused']=result.returncode==1 and any(n.startswith('test_cli_') for n in failures)
        out=''.join('FAIL '+name+'\n' for name in failures)+f'{passed}/{len(expected)} passed'
    if not (rec['refused'] if mutant else result.returncode==0):
        print(out[-3000:])
        raise SystemExit(1)
    print(out[-220:])
    return out

def lit(data):
    return 'b"'+''.join('\\x%02x'%b for b in data)+'"'

def replay():
    rows=(root/'oracle/names.txt').read_text().splitlines()
    tests=[]
    for i,row in enumerate(rows):
        name,a,b,_=row.split(' ')
        tests.append(f'pub fn test_cli_fe_name_{i}() -> bool:\n\tfacets fuel\n\tvar buf: FixedArray[u8,256]=fixed_new()')
        for kind,expected in [('camel',a),('screaming',b)]:
            n=len(expected)//2
            call=f'cli_{kind}(s: {lit(bytes.fromhex(name))}, edit dst: buf.as_mut_slice()'
            tests.append(f'\tif {call}.take_mut({n}))!={n}: return false')
            tests.append(f'\tif not buf.as_slice().eq_at(0,{lit(bytes.fromhex(expected))}): return false')
            if n: tests.append(f'\tif {call}.take_mut({n-1}))!=-1: return false')
        tests.append('\treturn true')
    tests.append('pub fn test_cli_fe_invalid() -> bool:\n\tfacets fuel\n\tvar buf: FixedArray[u8,8]=fixed_new()\n\treturn cli_camel(s: b"\\xff", edit dst: buf.as_mut_slice())==-2')
    report['names']=len(rows)
    return '\n'.join(tests)+'\n'

latest=sorted(Path('../../../base/snapshot').glob('[0-9]*'))[-1] if Path('../../../base/snapshot').exists() else None
for f in Path('vendor').glob('**/base/*.lsrk'):
    if latest:
        matches=[p.name for p in sorted(latest.parent.glob('[0-9]*')) if (p/f.name).is_file() and f.read_bytes()==(p/f.name).read_bytes()]
        print(f,'matches',*matches)
        assert latest.name in matches, f'{f} does not match snapshot {latest.name}'
    if f.parent==Path('vendor/base'): shutil.copy(f,work)
if latest:
    report['base_snapshot']=latest.name
    if Path('vendor/base/SNAPSHOT').read_text().strip()!=latest.name:
        print('base label predates the byte-identical snapshot',latest.name)
if Path('../emit/order').exists():
    for f in Path('vendor/emit').rglob('*'):
        if f.is_file():
            peer=Path('../emit')/f.relative_to('vendor/emit')
            assert f.read_bytes()==peer.read_bytes(), 'stale emitter dependency '+str(f)
deps.stage(work)
src='\n'.join(Path(p).read_text() for p in ['imports']+Path('order').read_text().split())
(work/'emit.lsrk').write_text(src)
test=[laser,'test','tests.lsrk']
mode=sys.argv[1:] or ['check']
def all_tests():
    return replay()+Path('oracle/misuse.lsrk').read_text()+'\n'.join(vectors.replay(root,lit,report))+'\n'

def persist():
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')

def short_stems():
    body=Path('export.lsrk').read_text()
    assert body.count('end-at>17')==1
    tests='\n'.join(vectors.replay(root,lit,{},'export'))+'\n'
    file=work/'stems.lsrk'
    file.write_text(src.replace(body,body.replace('end-at>17','end-at>18'))+tests)
    out=run(2,[laser,'test',file.name],True)
    assert 'FAIL test_cli_fe_kept_' in out
    report['rungs']['2'][-1].update(file='export',fault=['end-at>17','end-at>18'])
if mode==['stems']:
    short_stems()
    sys.exit()
if mode==['guards']:
    guards.verify(work,laser,run,src,report)
    (work/'guards.json').write_text(json.dumps(report,indent=2))
    sys.exit()
if mode==['types']:
    type_replay.verify(work,laser,run)
    sys.exit()
if mode==['names']:
    (work/'tests.lsrk').write_text(Path('imports').read_text().split(', base_validate')[0]+'\n'+Path('names.lsrk').read_text()+replay())
    run(2,test)
    sys.exit()
if mode[0]=='replay':
    (work/'tests.lsrk').write_text(src+Path('oracle/misuse.lsrk').read_text()+Path('oracle/guards.lsrk').read_text()+guards.cases()+(replay() if len(mode)==1 else '')+'\n'.join(vectors.replay(root,lit,report,mode[1] if len(mode)>1 else None))+'\n')
    run(2,test)
    sys.exit()
if mode in (['check'],['strict']):
    # No adapted sources are installed until the reference has exited.
    # Cargo has two jobs and the differential runner uses the other slot.
    from concurrent.futures import ThreadPoolExecutor
    import gate_test
    gate_test.check()
    stage.prepare()
    stage.reference()
    pool=ThreadPoolExecutor(max_workers=1)
    stock=pool.submit(integration.suite,report,'stock')
    if env.get('FE_SERIAL'): stock.result()
run(1,[laser,'build','emit.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libemit.a'])
cli=rust/'contract/cli'
gen=(cli/'src/forma_gen.rs').read_text()
(work/'reference.rs').write_text(gen[gen.index('pub fn camel'):gen.index('/// The design\'s names')])
shutil.copy(cli/'tests/it/forma_gen.rs',work/'fixture.rs')
shutil.copy('oracle/names.rs',work)
run(2,['rustc','--edition=2021','-O','names.rs','-L','.','-lstatic=emit'])
if mode==['library']: sys.exit()
if mode==['bench']:
    sweep.build(work)
    run(2,['rustc','--edition=2021','-O','sweep.rs','-L','.','-lstatic=emit'])
    out=run(2,['./names','bench'])+run(2,['./sweep','bench'])
    print(out)
    Path('samples.txt').write_text(out)
    import bench
    bench.summarize(Path('samples.txt'))
    sys.exit()
names=run(2,['./names'])
assert names==Path('oracle/names.txt').read_text()
report['sweep']=run(2,['./names','sweep']).strip()
sweep.build(work)
run(2,['rustc','--edition=2021','-O','sweep.rs','-L','.','-lstatic=emit'])
assert run(2,['./sweep'])==Path('oracle/arguments.txt').read_text()
assert run(2,['./sweep','seams'])==Path('oracle/seams.txt').read_text()
report['seam_sweep']=run(2,['./sweep','seam-sweep']).strip()
report['parts_sweep']=run(2,['./sweep','parts']).strip()
report['walk_sweep']=run(2,['./sweep','walk']).strip()
report['parser_sweep']=run(2,['./sweep','sweep']).strip()
run(1,[laser,'build','emit.lsrk','--target=wasm32','--release','--lean'])
if shutil.which('node'):
    report['wasm']=run(2,['node',root/'oracle/wasm.mjs']).strip()
else:
    report['wasm']='not run (node unavailable)'
tests=all_tests()
(work/'tests.lsrk').write_text(src+tests)
out=run(2,test)
assert report['rungs']['2'][-1]['passed']==tests.count('pub fn test_cli_')
# Each writer has a distinct test name. Refuse a bypass at every ABI.
def bypass(m):
    signature=m[0]
    answer='false' if '-> bool' in signature else '0'
    return signature+'\tif true: return '+answer+'\n'
bad,count=re.subn(r'(?m)^pub fn cli_.*?:\n(?:\tfacets [^\n]+\n)?',bypass,src)
(work/'mutant.lsrk').write_text(bad+tests)
out=run(2,[laser,'test','mutant.lsrk'],True)
report['bypassed_entries']=count
report['rejected_cases']=out.count('FAIL test_cli_')
for before,after in [('x==45','x==44'),('x>=48','x>48'),('x<=57','x<57'),('lower and base_uppercase(x)','false and base_uppercase(x)')]:
    assert before in src
    body=Path('imports').read_text().split(', base_validate')[0]+'\n'+Path('names.lsrk').read_text()
    (work/'fault.lsrk').write_text(body.replace(before,after,1)+replay())
    run(2,[laser,'test','fault.lsrk'],True)
    report['rungs']['2'][-1]['fault']=[before,after]
# Re-seed the individual boundary faults that a previous sample missed.
for file,before,after,case in [
    ('walk', 'if not cli_import_entry(', 'if false and not cli_import_entry(', 'walk_tree'),
    ('walk', 'if not cli_import_supply(', 'if cli_import_supply(', 'walk_tree'),
    ('admit', 'bytes<=(0xffffffff-at)/4', 'bytes<(0xffffffff-at)/4', 'at_reserve_limit'),
    ('writer', 'if n<0: return n', 'if false: return n', 'quote_refusal'),
    ('css', 'if base_validate(s)!=as_u64(s.len)', 'if false', 'invalid_css'),
    ('plan', 'if not cli_fe_valid(s) or s.read_u32_le(0)<2', 'if false', 'plan_encoding'),
    ('markers', 'if not cli_fe_valid(s) or s.read_u32_le(0)!=2',
        'if not cli_fe_valid(s) and s.read_u32_le(0)!=2', 'marker_arity'),
]:
    body=Path(file+'.lsrk').read_text()
    assert before in body and src.count(body)==1
    altered=src.replace(body,body.replace(before,after,1))
    (work/'boundary.lsrk').write_text(altered+Path('oracle/misuse.lsrk').read_text())
    out=run(2,[laser,'test','boundary.lsrk'],True)
    assert 'FAIL test_cli_fe_'+case in out
    report['rungs']['2'][-1].update(file=file,fault=[before,after],case=case)
short_stems()
# A diagnostic operation or an ID can disappear while the entry still runs.
cases='\n'.join(vectors.replay(root,lit,{},'seams'))+'\n'
for before,after in [
    ('if not cli_diagnostic_push(edit rows:, batch:, row:): return false','let _=row.id'),
    ('id: at+1, message: at+2','id: at+2, message: at+2'),
    ('if not cli_css_finish(', 'if false and not cli_css_finish('),
    ('if op==2: route=79', 'if op==2: route=73'),
    ('if not cli_call_open(', 'if false and not cli_call_open('),
    ('let outcome=cli_call_resume(edit call:, edit session:, edit active:, reply:)',
     'var outcome=cli_call_resume(edit call:, edit session:, edit active:, reply:)\n\toutcome.status=0'),
]:
    assert src.count(before)==1
    changed=src.replace(before,after)
    if 'cli_diagnostic_push' in before:
        changed=changed.replace(', cli_diagnostic_push,',',')
    (work/'diagnostic_fault.lsrk').write_text(changed+cases)
    out=run(2,[laser,'test','diagnostic_fault.lsrk'],True)
    assert 'FAIL test_cli_fe_seams_fe_css_turn' in out
    report['rungs']['2'][-1].update(file='admission',fault=[before,after])
type_replay.verify(work,laser,run)
guards.verify(work,laser,run,src,report)
if mode==['local']:
    (work/'local.json').write_text(json.dumps(report,indent=2))
    sys.exit()
if mode not in (['check'],['strict']): raise SystemExit('expected check, strict, replay, local or bench')
stock.result()
pool.shutdown()
persist()
stage.capture()
result=run(2,['cargo','test','--offline','--locked','-p','contract','--test','fe_oracle','capture_fe_','--','--test-threads=1'],cwd=stage.tree)
count=len(re.findall(r'^test .*capture_fe_.* \.\.\. ok$',result,re.M))
assert count==len(vectors.groups)+1
assert type_replay.answers(work)==Path('oracle/types.jsonl').read_text()
report['rungs']['2'][-1].update(passed=count)
vectors.encode(work,root,False)
stage.install()
integration.suite(report,'adapted')
import routing
routing.route(report)
persist()
print('Differential regressions',report['regressions'])
print('Integrated suites passed',report['integrated'])
sys.exit(int(bool(report['regressions']) or (mode==['strict'] and not report['integrated'])))
