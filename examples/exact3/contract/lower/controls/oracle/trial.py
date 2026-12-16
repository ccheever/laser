from check import *
from harvest import packets
code=program()
raw=(work/'test.tsv').read_text()
if len(sys.argv)>1:raw='\n'.join(l for l in raw.splitlines() if l.split('\t')[0] in sys.argv[1:])
suite=code+replay('')+packets(raw)
(work/'trial.lsrk').write_text(suite)
print(run('trial',laser,'test','trial.lsrk')[-200:])
