from pathlib import Path
import os,re,subprocess
from join import state,time_src,S
import folds,traces,locales

def cases(data):
    src=state().split('owner OsState:')[0]
    state_tests=traces.traces()
    helpers=state_tests.split('pub fn test_os_state_')[0]+traces.private_tests().split('pub fn test_os_cache')[0]
    for line in Path('oracle/mutations.tsv').read_text().splitlines():
        name,target,needle,replacement=line.split('\t')
        if target=='boundary':
            code=src
            tests=traces.boundaries(False)[len(src):]
        elif target=='time':
            code=time_src()
            tests=locales.time_tests()
        elif target=='fold':
            code=src.split('fn os_op(')[0]
            tests=folds.tests(data[:1])
        else:
            code=src
            test=re.search(r'pub fn test_os_'+target+r'\(\).*\n\treturn .*',state_tests)
            assert test, name
            tests=helpers+'\n'+test[0]+'\n'
        assert needle in code,name
        path=S/f'mutant_{name}.lsrk'
        path.write_text(code.replace(needle,replacement,1)+tests)
        yield name,path

if __name__=='__main__':
    for name,p in cases(folds.batches()):
        x=subprocess.run([os.environ['LASER'],'test',str(p)],capture_output=True,text=True)
        print(name,x.returncode,(x.stdout+x.stderr)[:200],flush=True)
