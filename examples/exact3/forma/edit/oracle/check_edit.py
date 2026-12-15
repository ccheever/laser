import hashlib, json, os, sys
from pathlib import Path
sys.path.insert(0, str(Path("oracle").resolve()))
import check as c
from production import assembly, sources, blob
from design import chunks
import faults
group=Path('edit')
local=group/'oracle'
c.work=c.target_dir/'forma-group-edit'
os.environ['CARGO_TARGET_DIR']=str(c.work/'cargo')
c.abi=c.work/'abi'
c.abi.mkdir(exist_ok=True,parents=True)
report=c.report
report['group']='edit'
mode=sys.argv[1:]
def stock_tree():
    for source,sha in c.identity['source_sha256'].items():
        assert hashlib.sha256((c.rust/source).read_bytes()).hexdigest()==sha,source
    return c.workspace('stock')

def harvest(stock):
    from examples import example
    raw=example(c,stock,local)
    markers=[s for s in raw.splitlines() if s.startswith('!')]
    rows=[(len(s)//2).to_bytes(4,'little').hex()+s for s in raw.splitlines() if not s.startswith('!')]
    assert len([s for s in markers if s.startswith('! case')])==47 and rows
    for file,lines in [('edit.txt',rows),('native.txt',markers)]:
        answers=local/file
        got='\n'.join(lines)+'\n'
        if mode==['harvest']: c.write(answers,got)
        if got!=answers.read_text():
            c.write(c.work/('actual-'+file),got)
            raise ValueError('oracle drift '+file)
    c.stage['vectors']={'edit':len(rows),'native':len(markers)-47,'cases':47}

def replay():
    return (local/'replay.lsrk').read_text()+chunks((local/'edit.txt').read_text(),'EDIT','forma_edit_replay',blob)

def main():
    if mode==['harvest']: return harvest(stock_tree())
    if mode==['compare']: return harvest(c.work/'integrated')
    body=assembly(sources('edit'))
    if mode==['seeds']:
        tests=replay()
        c.stage=report['rung2']
        c.stage['refused']=[]
        return faults.run(c,group,body,tests,tests.count("pub fn test_forma_"))
    if mode==['compile']:
        c.write(c.work/'forma.lsrk',body)
        return
    if mode in (['test'],['mutate'],['wasm']):
        tests=replay()
        program=c.work/'replay.lsrk'
        if mode==['mutate']:
            import re,subprocess
            names=re.findall(r'^pub fn (test_\w+)\(',tests,re.M)
            assert names
            entry="pub fn main() -> u32:\n"+''.join(f"\tif not {call}(): return {i+1}\n" for i,call in enumerate(names))+"\treturn 0\n"
            program=Path(os.environ['KMUTATE_ROOT'])/'probe.lsrk'
            program.write_text(body+tests+entry)
            r=subprocess.run([c.laser,'run',program,'--entry','main','--release'],stdout=subprocess.PIPE,text=True)
            sys.exit(0 if r.returncode==0 and r.stdout.strip()=='0' else 1)
        c.write(program,body+tests)
        if mode==['wasm']:
            c.write(c.work/'forma.lsrk',body)
            c.stage=report['wasm32']
            report['rung2']['passed']=tests.count('pub fn test_forma_')
            return c.wasm()
        import subprocess
        sys.exit(subprocess.call([c.laser,'test',program,'--pilot-fuel','50000000','--json']))
    c.build(body)
    if mode==['warm']:
        c.stage=report['rung3']
        return c.suites(stock_tree())
    c.stage=report['rung2']
    stock=stock_tree()
    if mode==['bench']:
        from bench import benchmark
        c.stage=report['bench']={}
        benchmark(c,stock,local)
        c.write(group/'baseline.json',json.dumps(report,indent=2)+'\n')
        return
    harvest(stock)
    tests=replay()
    program=c.work/'replay.lsrk'
    c.write(program,body+tests)
    result=json.loads(c.run(c.laser,'test',program,'--pilot-fuel','50000000','--json'))
    assert result['ok'] and result['arms']==c.arms and result['passed']>0
    c.stage.update(arms=c.arms,passed=result['passed'],refused=[])
    faults.run(c,group,body,tests,result['passed'])
    c.stage=report['wasm32']
    c.wasm()
    c.stage=report['rung3']
    from prepare import bypass
    c.integrate(stock,[(group,bypass)])
    harvest(c.work/'integrated')
    assert c.compiler_pin()==report['compiler_pin'] and c.tools()==report['tool_sha256']
    report['edit_rung3']=True

try:
    main()
except Exception as e:
    report['failures'].append(str(e))
    raise
finally:
    if not mode: c.write(group/'evidence.json',json.dumps(report,indent=2)+'\n')
