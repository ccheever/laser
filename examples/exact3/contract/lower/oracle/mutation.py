"""A kmutate copy runs a clean three-arm replay using the recorded answers."""
from pathlib import Path
import os,subprocess,sys,tempfile
from join import library
from replay import cases,replay

families={
    'identity':['identity'],
    'bytes':list(cases),
    'operand':['operand','local'],
    'error':['display','limit','merge','keep'],
    'warning_rank':['rank','line','keep'],
    'style_names':['lookup','press','rename','token'],
    'style_table':['lookup','press','rename','token'],
}
source=library()+replay(families[sys.argv[1]])
if sys.argv[2:]==['--fast']:
    from mutation_wasm import fixed_vectors
    fixed_vectors(source)
    sys.exit(0)
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
    k=Path(work)/'mutant.lsrk'
    k.write_text(source)
    sys.exit(subprocess.run([os.environ['LASER'],'test',k],cwd=work).returncode)
