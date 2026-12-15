import join,sys,os
from pathlib import Path
p=Path(os.environ['TMPDIR'])/'smoke.lsrk'
tests='\n'.join(Path(f).read_text() for f in sys.argv[2:] if f.endswith('.lsrk'))
p.write_text(join.join(sys.argv[1].split(','),tests)+tests)
os.execv(os.environ['LASER'],['laser','test' if tests else 'check',str(p)])
