"""Run the unmodified contract and exact-agent-mcp suites on a disposable tree."""
from pathlib import Path
import json
import os
import re
import shutil
import subprocess
import sys
from recover import recover

here=Path.cwd()
env=os.environ.copy()
rust=Path(env['RUST_TREE']).resolve()
work=Path(env['CARGO_TARGET_DIR']).resolve()/'locations'
tree=work/'tree'
fixtures=work.parent.parent/'contract-fixtures'
fixtures.mkdir(exist_ok=True)
shared=here.parent/'oracle/adapter'
env.update(CARGO_TARGET_DIR=str(tree/'target'),CARGO_PROFILE_TEST_DEBUG='0',
           TMPDIR=str(fixtures),CLI_WORK=str(work))
command=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract',
         '-p','exact-agent-mcp','--','--test-threads=2']
expected=[]
for module,file in [('map::portable_tests','src/map_tests.rs'),
                    ('source_locations','tests/it/source_locations.rs'),
                    ('source_map','tests/it/source_map.rs')]:
    text=(rust/'contract/cli'/file).read_text()
    for name in re.findall(r'(?m)^#\[test\]\s*fn (\w+)\(',text):
        expected.append(module+'::'+name)

def summarize(log,stage,code):
    text=log.read_text()
    split=re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp',text,maxsplit=1,flags=re.M)
    retry=work/(stage+'-recovered.log')
    recovered=recover(text,tree,env,retry)
    split[0]+='\n'+recovered
    text+='\n'+recovered
    tests=re.findall(r'^test (\S+)(?: - should panic)? \.\.\. ok$',text,re.M)
    result=dict(stage=stage,command=' '.join(command),exit=code,matched=len(set(expected)&set(tests)),
                missing=sorted(set(expected)-set(tests)))
    for label,section in zip(('contract','exact-agent-mcp'),split):
        result[label]={key:len(re.findall(r'^test \S+(?: - should panic)? \.\.\. '+word,section,re.M))
                       for key,word in [('passed','ok'),('failed','FAILED'),('ignored','ignored')]}
    result['aborted']=re.findall(r'^ABORT .*$',text,re.M)
    if recovered:
        result['recovery']='it --list and it --test-threads=2 --exact for unreported tests, each stack_depth test isolated'
        result['recovered']=len(re.findall(r'^test \S+(?: - should panic)? \.\.\.',recovered,re.M))
    result['crash_output']=re.findall(r'^.*(?:overflowed its stack|fatal runtime error).+$',text,re.M)
    result['failure_output']=[m.replace(str(tree),'$TREE').replace(str(fixtures),'$FIXTURES')[:3000] for m in re.findall(r'---- [^\n]+ stdout ----.*?(?=\nfailures:|\n---- )',text,re.S)]
    result['errors']=re.findall(r'^test .* \.\.\. FAILED$',text,re.M)
    if code or len(split)!=2 or result['missing']:
        result['output']=text[-1400:].replace(str(tree),'$TREE').replace(str(fixtures),'$FIXTURES')
    print(stage,result.get('contract'),result.get('exact-agent-mcp'),result['missing'],result['aborted'],flush=True)
    return result

def suite(stage):
    log=work/(stage+'.log')
    with log.open('w') as out:
        status=subprocess.run(command,cwd=tree,env=env,stdout=out,stderr=subprocess.STDOUT)
    return summarize(log,stage,status.returncode)

def run():
    if len(sys.argv)==3 and sys.argv[1]=='repeat':
        # Resume the comparison using the completed baseline from this tree.
        saved=json.loads(Path(sys.argv[2]).read_text())
        assert saved['exact3_pin']==env['EXACT3_PIN']
        assert saved['rustc_version']==subprocess.check_output(['rustc','--version'],text=True).strip()
        original=saved['rungs']['3'][0]
        assert original['stage']=='stock' and original['command']==' '.join(command)
    elif len(sys.argv)==4 and sys.argv[1]=='resume':
        original=summarize(Path(sys.argv[2]),'stock',int(sys.argv[3]))
        assert 'exact-agent-mcp' in original
    else:
        subprocess.run(['python3',shared/'integrate.py','stock','locations'],cwd=work,env=env,check=True)
        for name in ('map','style_sites','omitted_sites','selection_sites','component_costs'):
            (tree/'contract/cli/src'/(name+'.rs')).touch()
        original=suite('stock')
    # Cargo can overwrite these paths on the adapted build.
    log=(work/'stock.log').read_text()
    for label,key in [('unittests src/lib.rs','unit'),('tests/it/main.rs','integration'),('tests/behavior.rs','behavior')]:
        match=re.search(r'Running '+re.escape(label)+r' \(([^)]+)\)',log)
        assert match,label
        shutil.copy2(tree/match[1],work/('stock-'+key))
    subprocess.run(['python3',here/'oracle/adapter/install.py'],cwd=work,env=env,check=True)
    env['RUSTC_WRAPPER']=str(shared/'compiler.py')
    env['RUSTDOCFLAGS']='-L dependency='+str(work)+' --extern cli_k='+str(work/'libcli_k.rlib')
    return [original,suite('adapted')]

results=run()
evidence=Path(env.get('LOC_EVIDENCE','evidence.json'))
info=json.loads(evidence.read_text())
assert info['compiler_pin']==env['K_PIN']
assert info['exact3_pin']==env['EXACT3_PIN']
assert len(expected)==48
for result in results:
    result['assignment']={key:sum(n.startswith(key+'::') and n not in result['missing'] for n in expected)
                          for key in ('map::portable_tests','source_map','source_locations')}
info['rungs']['3']=results
info['required_cases']=sorted(expected)
before,after=[set(r['errors']+r['aborted']) for r in results]
info['delta']={'only_stock':sorted(before-after),'only_adapted':sorted(after-before)}
info['integration']={'setup':'python3 ../oracle/adapter/integrate.py stock locations',
                     'adapter':'python3 oracle/adapter/install.py',
                     'harness':'python3 oracle/integrate.py'}
output=json.dumps(info,indent=2)
for real,label in [(str(tree),'$TREE'),(str(fixtures),'$FIXTURES'),(str(work),'$WORK'),
                   (str(rust),'$RUST_TREE'),(str(Path.home()),'$HOME')]:
    output=output.replace(real,label)
evidence.write_text(output+'\n')
for r in results:
    assert not r['missing'] and r['matched']==len(expected)
    assert r['exact-agent-mcp']['passed'] and not r['exact-agent-mcp']['failed']
    assert r['contract']['passed'] and r['contract']['failed']==len(r['errors'])
    assert r['exit']==(101 if r['errors'] or r['aborted'] else 0),r['exit']
assert not any(info['delta'].values()),info['delta']
assert results[0]['crash_output']==results[1]['crash_output']
print('Matched named failures and isolated aborts',len(before))
for name in ('contract','exact-agent-mcp'):
    assert results[0][name]==results[-1][name]
