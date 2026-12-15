"""Run the committed vector and protocol tests that can reach this K file."""
from pathlib import Path
import os, re, resource, shutil, subprocess, sys
from cases import cases
from mutants import select

file=Path(sys.argv[1])
modules=Path('modules').read_text().split()
assert str(file) in modules and not file.is_absolute()
body='\n'.join(re.sub(r'^from "fields.lsrk" import .*$', '', Path(x).read_text(),flags=re.M) for x in modules)
tests=cases(Path('oracle/vectors.txt').read_text(),{})
replay='\n'.join(x.read_text() for x in sorted(Path('oracle').glob('*.lsrk'))+sorted(Path('oracle/seeds').glob('*.lsrk')))
unit=select(body+replay+''.join(tests.values()),file=file.read_text())
Path('seed.lsrk').write_text(unit)
os.environ.setdefault('NATIVE_CLANG',shutil.which('clang'))
wasm=Path(shutil.which('llvm-ar') or os.environ['NATIVE_CLANG']).with_name('clang')
os.environ.setdefault('WASM_CLANG',str(wasm))
os.environ['PATH']=str(Path('oracle').resolve())+os.pathsep+os.environ['PATH']
# Mutating a loop bound can prevent termination.
resource.setrlimit(resource.RLIMIT_CPU,(15,20))
subprocess.run([os.environ['LASER'],'build','seed.lsrk','--target=wasm32','--lean','--release',
                '--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o','seed.wasm'],check=True)
sys.exit(subprocess.call(['node','oracle/wasm.mjs','seed.wasm']))
