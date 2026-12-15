import os,sys
from pathlib import Path
import join,vectors
name=sys.argv[1]
tests,n=getattr(vectors,name)(Path('oracle/vectors.tsv').read_text())
assert n
path=Path('mutant.lsrk')
path.write_text(join.join([name],tests)+tests)
os.execv(os.environ['LASER'],['laser','test',str(path)])
