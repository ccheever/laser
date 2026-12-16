"""Check for providers separately from illustrating an unresolved K call."""
import os
import re
import subprocess
from pathlib import Path

here = Path(__file__).resolve().parent
cli = here.parents[1]
definitions = {}
for src in cli.rglob('*.lsrk'):
    if 'repro' in src.parts:
        continue
    for name in re.findall(r'^pub fn (cli_\w+)\(',src.read_text(),re.M):
        definitions.setdefault(name,[]).append(str(src.relative_to(cli)))
for test in sorted(here.glob('*.lsrk')):
    needed = re.search(r'return (\w+)',test.read_text())[1]
    print(test.name, needed, definitions.get(needed, []))
    result = subprocess.run([os.environ['LASER'],'check',test.name],cwd=here,text=True,
                            stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    print(result.stdout.strip())
    if needed in definitions:
        raise SystemExit('Provider published. Verify its contract and update the blocker.')
    assert result.returncode != 0 and needed in result.stdout
