"""Replay the production dataset job and its direct dependencies alone."""
import hashlib, json, os, re, subprocess, sys
from pathlib import Path
root=Path(os.environ['VOCAB_ORIGINAL']).parent
sys.path.insert(0,str(root/'oracle'))
from job import plan, joined, reachable
from join import library

def program():
    tests=Path('oracle/job_tests.lsrk').read_text()
    names=re.findall(r'^pub fn (test_cl_vocabulary_job_\w+)\(',tests,re.M)
    assert names
    src='\n'.join([library(syntax=True),plan(root),joined(Path('dataset.lsrk')),
                   joined(Path('dataset_job.lsrk')),joined(Path('oracle/overlay.lsrk')),tests])
    return reachable(src,names),names

def signature():
    src,names=program()
    keys={'program':hashlib.sha256(src.encode()).hexdigest(),'pin':os.environ['K_PIN']}
    for name in ['dataset_job.lsrk','oracle/job.py','oracle/job_mutant.py','oracle/job_tests.lsrk',
                 'oracle/overlay.lsrk','oracle/wasm.js']:
        keys[name]=hashlib.sha256(Path(name).read_bytes()).hexdigest()
    return keys

if __name__=='__main__':
    src,names=program()
    work=Path(os.environ['VOCAB_MUTATIONS'])/hashlib.sha256(src.encode()).hexdigest()
    work.mkdir(parents=True,exist_ok=True)
    path=work/'suite.lsrk'
    if sys.argv[1]=='native':
        path.write_text(src)
        subprocess.run([os.environ['LASER'],'test',path,'--native-timeout-ms','3600000'],check=True)
    else:
        path.write_text(src.replace('pub fn test_', '@export_abi\npub fn test_'))
        exports=[arg for name in names for arg in ('--wasm-export','laser_'+name)]
        with (work/'build.log').open('w') as f:
            subprocess.run([os.environ['LASER'],'build',path.name,'--target=wasm32','--dev','--lean',*exports,
                           '--wasm-ld-arg','-zstack-size=1048576'],cwd=work,stdout=f,stderr=subprocess.STDOUT,check=True)
        subprocess.run(['node',Path('oracle/wasm.js').resolve(),str(len(names))],cwd=work,check=True)
