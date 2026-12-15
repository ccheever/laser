"""Called in the kmutate copy. Load its code and committed reference data."""
import os, subprocess, tempfile
from pathlib import Path
from focus import focus
from join import body, read, src, vendor
from replay import replay

runner=Path(os.environ['CL_RUNNER'])
with tempfile.TemporaryDirectory(dir=runner.parent) as tmp:
    prefix=(runner.parent/'foundation').read_text()+'\n'+''.join(read('vendor/'+v) for v in vendor)
    tests=replay((src/'oracle/vectors.tsv').read_text())
    path=Path(tmp)/'mutant.lsrk'
    path.write_text(focus(prefix+body()+tests,os.environ['CL_STEM']))
    raise SystemExit(subprocess.run([runner,path],cwd=tmp).returncode)
