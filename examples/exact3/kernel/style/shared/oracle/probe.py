"""Rebuild one importing consumer for a focused mutation trial."""
import os,sys,subprocess,shutil
from pathlib import Path
name=sys.argv[1]
work=Path(os.environ['KMUTATE_ROOT'])/('consumer_'+name)
work.mkdir(exist_ok=True,parents=True)
subprocess.run([sys.executable,'-B','shared/vendor.py',work/'api.lsrk',name],check=True)
test=work/'client.lsrk'
shutil.copy('shared/oracle/'+name+'_tests.lsrk',test)
os.execv(os.environ['LASER'],[os.environ['LASER'],'test',str(test),'--json'])
