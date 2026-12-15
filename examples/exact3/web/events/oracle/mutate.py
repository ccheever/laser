"""Use the same committed replay in an isolated mutation directory."""
import os, subprocess, shutil
from pathlib import Path as P

root = P.cwd()
source = P(os.environ['EVENT_ROOT'])
for p in [source.parent/'types.lsrk',*(source/'vendor/base').glob('*.lsrk')]:
    shutil.copyfile(p,root/p.name)
lines='\n'.join(p.read_text() for p in sorted(root.glob('*.lsrk')) if (source/p.name).is_file()).splitlines()
body='\n'.join(sorted(lines,key=lambda line:not line.startswith('from "')))
(root/'mutant.lsrk').write_text(body+'\n'+P(os.environ['EVENT_TESTS']).read_text())
subprocess.run([os.environ['LASER'],'build','mutant.lsrk','--lean','--release',
                '--target=wasm32','-o','mutant.wasm'],check=True)
subprocess.run(['node',source/'oracle/wasm.mjs','mutant.wasm'],check=True,timeout=15)
