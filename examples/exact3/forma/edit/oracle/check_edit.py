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
    dst=stock/'forma/examples/edit.rs'
    c.write(dst,(local/'harvest.rs').read_text())
    raw=c.cargo(stock,'run','-p','exact-forma','--example','edit')
    assert raw
    answers=local/'edit.txt'
    if mode==['harvest']: c.write(answers,raw)
    assert raw==answers.read_text(),'oracle drift'
    c.stage['vectors']={'edit':len(raw.splitlines())}

def replay():
    return (local/'replay.lsrk').read_text()+chunks((local/'edit.txt').read_text(),'EDIT','forma_edit_replay',blob)

def main():
    if mode==['harvest']: return harvest(stock_tree())
    body=assembly(sources('edit'))
    if mode==['compile']:
        c.write(c.work/'forma.lsrk',body)
        return
    c.build(body)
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
    result=json.loads(c.run(c.laser,'test',program,'--json'))
    assert result['ok'] and result['arms']==c.arms and result['passed']>0
    c.stage.update(arms=c.arms,passed=result['passed'],refused=[])
    faults.run(c,group,body,tests,result['passed'])
    c.stage=report['wasm32']
    c.wasm()

try:
    main()
except Exception as e:
    report['failures'].append(str(e))
    raise
finally:
    if not mode: c.write(group/'evidence.json',json.dumps(report,indent=2)+'\n')
