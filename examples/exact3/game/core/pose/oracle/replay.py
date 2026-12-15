import os, json, subprocess
from pathlib import Path
here = Path(__file__).resolve().parent
code = Path('pose.lsrk').read_text() + (here/'replay.lsrk').read_text()
data = Path('roots.bin').read_bytes()
assert len(data)==404*88
escaped = ''.join(f'\\x{b:02x}' for b in data)
code += f'\npub fn test_gc_pose_roots() -> u32:\n\treturn gc_pose_roots(b"{escaped}")\n'
def run(text):
    Path('tests.lsrk').write_text(text)
    result = subprocess.run([os.environ['LASER'],'test','tests.lsrk','--json'],stdout=subprocess.PIPE,text=True)
    print(result.stdout,flush=True)
    return json.loads(result.stdout)
assert run(code)['passed']==1
assert run(code.replace('pages and own','pages or own'))['passed']==0
