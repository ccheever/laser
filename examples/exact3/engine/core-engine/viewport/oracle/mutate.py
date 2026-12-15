import os,subprocess,sys
from pathlib import Path as P
import run,vectors
p=P("mutant.lsrk")
tests=run.sample_tests()
if sys.argv[1] in ('owner','scroll','host','measure'): tests=P('oracle/'+sys.argv[1]+'_test.lsrk').read_text()
elif sys.argv[1]=='resize': tests=P('oracle/resize_test.lsrk').read_text()+P('oracle/replay.lsrk').read_text()+vectors.traces()[vectors.traces().index('@export_abi\npub fn test_ce_viewport_trace_0'):]
elif sys.argv[1]!='sample': tests+=vectors.traces()
p.write_text(run.production()+tests)
sys.exit(subprocess.run([run.laser,'test',p]).returncode)
