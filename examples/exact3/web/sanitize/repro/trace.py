"""Diagnostic only. Show exactly which original cases have no sanitizer calls."""
import os
from pathlib import Path
import subprocess
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0,str(here.parent/'oracle'))
from capture import cases, w

trace = w/(sys.argv[1] if len(sys.argv)>1 else 'exact-static-web.calls')
with trace.open() as stream:
    names = {line.partition('\t')[0] for line in stream}
tests = sum(cases(),[])
# Names are Rust identifiers and module separators taken from the three tests.
observed = ''.join(name+'\\n' for name in sorted(names.intersection(tests)))
program = (here/'trace.lsrk').read_text() + f'\nconst WEB_SANITIZE_TRACE: Slice[u8]=b"{observed}"\n'
for i,name in enumerate(tests):
    program += f'pub fn test_web_sanitize_case_{i}() -> bool:\n'
    program += f'\treturn web_sanitize_recorded(names: WEB_SANITIZE_TRACE, test: b"{name}")\n'
    if name not in names:
        print(f'case_{i} {name}',flush=True)
path = w/'callers.lsrk'
path.write_text(program)
sys.exit(subprocess.run([os.environ['LASER'],'test',path],cwd=w).returncode)
