"""Replay each initially surviving edit against the current committed tests.

kmutate records the changed token and line but omits its column. When a
token is repeated, test each matching occurrence independently.
"""
import csv, json, os, re, resource, subprocess, sys, tempfile
from pathlib import Path
from native import native_env, complete
from focus import focused, join, replay, limited

def limits():
    resource.setrlimit(resource.RLIMIT_CPU, (12, 16))

def check(program, target, file):
    file.write_text(focused(program, {target}))
    with native_env() as env:
        run=subprocess.run([os.environ['LASER'],'test',file,'--json'],capture_output=True,text=True,preexec_fn=limits,env=env)
    try:
        verdict=json.loads(run.stdout)
    except ValueError:
        raise RuntimeError((target,run.returncode,run.stderr[:800],run.stdout[:400]))
    complete(verdict,file)
    if verdict['ok']:
        assert not run.returncode and verdict['passed']>0
        return 'survived'
    assert run.returncode and verdict['failed']>0
    return 'failed-test'

def empty_scratch(program, root):
    # Test the unchanged binding first, then require a Rust assertion
    # failure from this edit. A build failure cannot count as a kill.
    source=root/'data.lsrk'
    source.write_text(program)
    subprocess.run([os.environ['LASER'],'build',source,'--release','--lean',
                    '--emit-abi',root/'abi','--static-lib',root/'libcd.a'],check=True,stdout=subprocess.PIPE)
    rs=root/'empty.rs'
    rs.write_text('mod k { include!("abi/data.rs"); }\n'+Path('oracle/empty.rs').read_text()+
                  'fn main() { empty_scratch(); }\n')
    subprocess.run(['rustc','--edition=2021',rs,'-L',root,'-lstatic=cd','-o',root/'empty'],check=True)
    run=subprocess.run([root/'empty'],capture_output=True,text=True)
    if run.returncode==0: return 'survived'
    assert 'assertion' in run.stderr and 'Ok(true)' in run.stderr,run.stderr
    return 'failed-abi-test'

def positions(line, token):
    pattern=re.escape(token)
    if token[0].isalnum(): pattern=r'(?<!\w)'+pattern
    if token[-1].isalnum(): pattern+=r'(?!\w)'
    if token in ('<','>','+','-','*','/','='):
        pattern=r'(?<![<>=!])'+pattern+r'(?![<>=])'
    return [m.start() for m in re.finditer(pattern,line)]

def main(files):
    program=join(join(['order','hosted']).split())
    vectors=join(['oracle/vectors.lsrk','oracle/schemas.lsrk'])+replay(Path('oracle/state.txt').read_text().splitlines())
    with tempfile.TemporaryDirectory() as d:
        test=Path(d)/'survivor.lsrk'
        for raw in files:
            done=set()
            with open(raw) as f:
                for r in csv.DictReader(f,delimiter='\t'):
                    if r['result']!='SURVIVED': continue
                    path=Path(r['file'])
                    source=path.read_text()
                    lines=source.splitlines(keepends=True)
                    i=int(r['line'])-1
                    line=lines[i]
                    assert line.strip()==r['source'].strip(), (raw,i+1,line,r)
                    before=''.join(lines[:i])
                    shared=path.parent==Path('shared')
                    start=(0 if shared else program.index(source))+len(before)
                    base=source if shared else program
                    name=re.findall(r'(?m)^(?:pub )?fn (\w+)',before+line)[-1]
                    old,new=r['was'],r['became']
                    where=positions(line,old)
                    assert where,(path,i+1,old,line)
                    for j in where:
                        if (i,j,old,new) in done: continue
                        done.add((i,j,old,new))
                        at=start+j
                        assert base[at:at+len(old)]==old
                        mutant=base[:at]+('' if new=='(removed)' else new)+base[at+len(old):]
                        if shared:
                            client=Path('shared/core_data_test.lsrk').read_text()
                            body=re.sub(r'(?m)^from .*\n','',client)
                            result=check(mutant+'\n'+body,name,test)
                        else:
                            result=check(mutant+limited(mutant)+vectors,name,test)
                        if result=='survived' and name=='cd_request_key_scoped':
                            assert empty_scratch(program,test.parent)=='survived'
                            result=empty_scratch(mutant,test.parent)
                        print(path,i+1,j+1,old,new,result,sep='\t',flush=True)

if __name__=='__main__':
    main(sys.argv[1:])
