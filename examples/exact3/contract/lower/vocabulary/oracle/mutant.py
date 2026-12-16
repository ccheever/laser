"""Recompile a kmutate copy in scratch and replay all checked-in answers."""
import hashlib
import os
import re
import subprocess
import sys
from pathlib import Path

# kmutate copies this group, so obtain only the fixed upstream join machinery
# from the unmodified parent. Read all group fragments from the working copy.
original=Path(os.environ['VOCAB_ORIGINAL']).resolve()
sys.path.insert(0,str(original/'oracle'))
import join_group
from vocabulary_cases import tests
join_group.here=Path.cwd()
cache=Path(os.environ['VOCAB_MUTATIONS'])/str(os.getpid())
cache.mkdir(parents=True,exist_ok=True)
source=join_group.wasm_join(join_group.assemble(cache))
cases=tests(Path('oracle/answers.tsv').read_text())+'\n'+Path('oracle/boundaries.lsrk').read_text()+'\n'+Path('oracle/job_tests.lsrk').read_text()
cases+='\n'+Path('oracle/sweep_guards.lsrk').read_text()
if sys.argv[1:]==['native']:
    path=cache/'native.lsrk'
    path.write_text(source+'\n'+cases)
    sys.exit(subprocess.run([os.environ['LASER'],'test',path,'--pilot-fuel','200000000',
                            '--native-timeout-ms','3600000']).returncode)
names=re.findall(r'^pub fn (test_cl_vocabulary_\w+)\(',cases,re.M)
source+='\n'+cases.replace('pub fn test_', '@export_abi\npub fn test_')
siblings=join_group.modules
key=hashlib.sha256(source.encode()+b''.join((cache/name).read_bytes() for name in siblings)
                   +Path('oracle/wasm.js').read_bytes()+os.environ['K_PIN'].encode()).hexdigest()
work=cache/key
work.mkdir(exist_ok=True)
if (work/'passed').exists():
    sys.exit(0)
for name in siblings: (work/name).write_bytes((cache/name).read_bytes())
(work/'suite.lsrk').write_text(source)
exports=[arg for name in names for arg in ('--wasm-export','laser_'+name)]
with (work/'build.log').open('w') as f:
    subprocess.run([os.environ['LASER'],'build','suite.lsrk','--dev','--target=wasm32','--lean',
                    *exports,'--wasm-ld-arg','-zstack-size=1048576'],cwd=work,
                    stdout=f,stderr=subprocess.STDOUT,check=True)
p=subprocess.run(['node',Path('oracle/wasm.js').resolve(),str(len(names))],cwd=work,
                 stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
(work/'result.log').write_text(p.stdout)
print(p.stdout)
if p.returncode: sys.exit(p.returncode)
(work/'passed').write_text(key)
