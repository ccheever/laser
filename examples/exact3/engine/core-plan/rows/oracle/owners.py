"""Native owners import their public record declarations exactly once."""
from pathlib import Path
import os,shutil,re,subprocess
units={
    'cohort':('CpRowsBatch',None,None),
    'patch':('CpRowsPatch','patch_types','patch_store'),
    'payload':('CpRowsPayload','retained_types','retained'),
}

def inline(src):
    return re.sub(r'^from "[^"]+" import [\w, ]+\n','',src,flags=re.M)

def build(work,run,name,seed=None):
    owner,types,helper=units[name]
    if name=='cohort':
        import cohort
        source=cohort.source(work,inline)
    else:
        shutil.copy(types+'.lsrk',work)
        source=Path(helper+'.lsrk').read_text()+'\n'+inline(Path(name+'.lsrk').read_text())
    if seed:
        assert source.count(seed[0])==1
        source=source.replace(*seed)
    (work/(name+'.lsrk')).write_text(source)
    run(1,os.environ['LASER'],'build',name+'.lsrk','--release','--lean','--owner',owner,
        '--symbol-prefix','cp_'+owner+'_','--emit-abi','abi','--static-lib','abi/lib'+name+'.a')

def tests():
    return ''.join('\n'+Path('oracle',helper+'.lsrk').read_text() for _,_,helper in units.values() if helper)

def probe(work,name,seed,confirm=False):
    def run(r,*cmd):
        subprocess.run(cmd,cwd=work,check=True)
    build(work,run,name,seed)
    program=name+'_checks'
    shutil.copy('oracle/adapter/'+program+'.rs',work)
    run(2,'rustc','--edition=2021',*(['-O'] if confirm else []),program+'.rs','-L','abi','-lstatic='+name)
    subprocess.run(['./'+program],cwd=work,check=True,timeout=10,stderr=subprocess.PIPE if seed else None)
