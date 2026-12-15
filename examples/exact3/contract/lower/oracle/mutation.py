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
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
    k=Path(work)/'mutant.lsrk'
    k.write_text(library()+replay(families[sys.argv[1]]))
    sys.exit(subprocess.run([os.environ['LASER'],'test',k],cwd=work).returncode)
