import csv, hashlib, importlib.util, json, os, sys
from pathlib import Path
sys.path.insert(0, str(Path("oracle").resolve()))
import check as c
from production import assembly, sources, blob, through
from design import chunks
import faults
from standalone import vendor
from suites import coverage, suites
c.suites=suites
group=Path('edit')
local=group/'oracle'
c.work=c.target_dir/'forma-group-edit'
os.environ['CARGO_TARGET_DIR']=str(c.work/'cargo')
c.abi=c.work/('timing-abi' if sys.argv[1:]==['bench'] else 'abi')
c.abi.mkdir(exist_ok=True,parents=True)
report=c.report
report['group']='edit'
# The native C compiler and linker choice that check.sh made on this host.
import subprocess as _sp
report['native_cc']=dict(selected=os.environ.get('CLANG_USED','').split(),
                         version=_sp.check_output(['clang','--version'],text=True).splitlines()[0])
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
    cases=[s for s in markers if s.startswith('! case ')]
    assert rows and cases and len(cases)==len(set(cases))
    for file,lines in [('edit.txt',rows),('native.txt',markers)]:
        answers=local/file
        got='\n'.join(lines)+'\n'
        if mode==['harvest']: c.write(answers,got)
        if got!=answers.read_text():
            c.write(c.work/('actual-'+file),got)
            raise ValueError('oracle drift '+file)
    # guards.txt is harvested from the stock crate by probe.py (harvest mode)
    # and replayed with edit.txt; count its rows with the rest.
    guards=(local/'guards.txt').read_text().splitlines()
    c.stage['vectors']={'edit':len(rows),'guards':len(guards),'native':len(markers)-len(cases),'cases':len(cases)}

def replay():
    return (local/'replay.lsrk').read_text()+chunks((local/'edit.txt').read_text()+(local/'guards.txt').read_text(),'EDIT','forma_edit_replay',blob)

def adapters():
    # Match the lead runner's dependency order. A still-unported sibling
    # supplies its Rust API. Every landed adapter runs before our own.
    result=[]
    with open('GROUPS.tsv') as f:
        for row in csv.DictReader(f,delimiter='\t'):
            name=row['group']
            path=Path(name)/'oracle/prepare.py'
            if path.is_file():
                spec=importlib.util.spec_from_file_location(name+'_setup',path)
                module=importlib.util.module_from_spec(spec)
                spec.loader.exec_module(module)
                if hasattr(module,'bypass'):
                    result.append((Path(name),module.bypass))
            if name=='edit': break
    assert result[-1][0]==group
    return result

def main():
    if mode and mode[0]=='probe':
        from probe import run
        stock=c.work/'stock'
        c.work=c.work/'probe-build'
        c.abi=c.work/'abi'
        c.abi.mkdir(exist_ok=True,parents=True)
        c.build(assembly(sources('edit')))
        c.stage=report['rung3']
        return run(c,stock,local,int(mode[1]))
    if mode==['harvest']:
        from probe import run
        stock=stock_tree()
        harvest(stock)
        c.abi=c.work/'harvest-abi'
        c.abi.mkdir(exist_ok=True)
        c.build(assembly(sources('edit')))
        return run(c,stock,local,0,harvest=True)
    if mode==['compare']: return harvest(c.work/'integrated')
    body=assembly(sources('edit'))
    if mode==['seeds']:
        tests=replay()
        c.stage=report['rung2']
        c.stage['refused']=[]
        return faults.run(c,group,body,tests,tests.count("pub fn test_forma_"))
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
    assert mode in ([], ['warm'], ['bench']), mode
    report['vendor']=vendor()
    report['coverage']=coverage()
    toolchain=(c.rust/'rust-toolchain.toml').read_text()
    assert report['rustc'].split()[1]==toolchain.split('channel = "')[1].split('"')[0]
    production=body if mode else through('edit')
    c.build(production)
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
    c.write(program,production+tests)
    result=json.loads(c.run(c.laser,'test',program,'--pilot-fuel','50000000','--json'))
    assert result['ok'] and result['arms']==c.arms and result['passed']>0
    c.stage.update(arms=c.arms,passed=result['passed'],refused=[],
                   fuel_exhausted=result['fuel_exhausted'],
                   mutation_source_sha256=hashlib.sha256(body.encode()).hexdigest())
    assert result['fuel_exhausted']==0
    from edit_audit import recorded
    c.stage['recorded_independent_audit']=recorded()
    faults.run(c,group,body,tests,result['passed'])
    c.stage=report['wasm32']
    c.wasm()
    c.stage=report['rung3']
    providers=adapters()
    c.stage['adapters']=['core']+[str(d) for d,_ in providers]
    c.integrate(stock,providers)
    harvest(c.work/'integrated')
    from probe import run
    run(c,stock,local,1_000_000)
    assert c.compiler_pin()==report['compiler_pin'] and c.tools()==report['tool_sha256']
    report['edit_rung3']=True
    print('edit passed',report['rung2']['vectors'],len(report['rung2']['refused']),'named mutations',flush=True)

try:
    main()
except Exception as e:
    report['failures'].append(str(e))
    raise
finally:
    if not mode:
        text=json.dumps(report,indent=2)+'\n'
        c.write(c.work/'evidence.json',text)
        # Publish only a fully successful run. No intermediate source edits.
        out=group/'evidence.json'
        if not report['failures'] and (not out.exists() or out.read_text()!=text):
            import tempfile
            with tempfile.NamedTemporaryFile(mode='w',dir=group,delete=False) as stream:
                stream.write(text)
            tmp=Path(stream.name)
            tmp.chmod(0o644)
            tmp.replace(out)
