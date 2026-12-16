"""A fault earns credit only for a differing result at run time."""
import hashlib
from pathlib import Path
import shutil, tempfile, os, re, subprocess

edits={
    'required':('if required:', 'if not required:'),
    'both':('if new: return 4', 'if new: return 2'),
    'deadline':('running<workers:', 'running<=workers:'),
    'build':('early[i]==0 and', 'early[i]!=0 and'),
    'prerequisite':('state[p]!=2', 'state[p]==2'),
    'edge_probe':('result_words[0]+=1\n\t\t\tif', 'result_words[0]+=0\n\t\t\tif'),
    'completion':('t<=now:', 't<now:'),
    'start':('now+f64_from_bits(seconds[chosen])','0.0+f64_from_bits(seconds[chosen])'),
    'compilation':('ends[compilation]=seconds[compilation]', 'ends[compilation]=0'),
    'cancel':('if scan[2]==1: return 2', 'if scan[2]==1: return 1'),
    'stalled':('if running==0: return 1','if running==0: return 2'),
    'record':('trace[at*3+1]=row.start_bits','trace[at*3+1]=row.end_bits')
}

def wasm(run,stage,vectors,mutant=False):
    output=run(['node','oracle/wasm.js',stage/'replay.wasm',vectors],reject=mutant)
    if mutant:
        assert 'AssertionError' in output, output[-900:]
    else:
        assert int(output)==len(vectors.read_text().splitlines())
        return int(output)


def build(run,laser,stage):
    run([laser,'build','replay.lsrk','--lean','--dev','--target=wasm32','-o','replay.wasm'],cwd=stage)


def named(run,laser,stage,vectors):
    src=(stage/'replay.lsrk').read_text()
    refused=[]
    with tempfile.TemporaryDirectory() as folder:
        tmp=Path(folder)
        for path in stage.glob('*.lsrk'):
            shutil.copy(path,tmp)
        for name,(before,after) in edits.items():
            assert before in src,name
            (tmp/'replay.lsrk').write_text(src.replace(before,after,1))
            build(run,laser,tmp)
            wasm(run,tmp,vectors,True)
            refused.append(name)
    return refused
