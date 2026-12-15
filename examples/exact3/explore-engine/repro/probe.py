"""Check the provider inventory before reproducing an unresolved request.
Names come from the upstream interface tables. Parameters illustrate our
handle requirements. These are negative probes outside the production graph.
"""
import os, re, subprocess
from pathlib import Path

names=set()
for source in Path('vendor').rglob('*.lsrk'):
    names.update(re.findall(r'(?m)^(?:pub )?fn (\w+)\(',source.read_text()))
for probe in sorted(Path('repro').glob('*.lsrk')):
    required=re.search(r'return (\w+)\(',probe.read_text())[1]
    if required in names:
        raise SystemExit(f'{required} is available, revisit {probe}')
    p=subprocess.run([os.environ['LASER'],'check',probe],capture_output=True,text=True)
    output=p.stdout+p.stderr
    assert p.returncode!=0 and 'LSR0102' in output and required in output,output
    print(output.strip())
