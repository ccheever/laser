import os,subprocess,sys
from pathlib import Path as P
import run,vectors
p=P("mutant.lsrk")
tests=run.sample_tests()
if sys.argv[1]!='sample': tests+=vectors.traces()
p.write_text(run.production()+tests)
sys.exit(subprocess.run([run.laser,'test',p]).returncode)
