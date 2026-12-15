"""Look for real providers before testing the unlinked call sites."""
from pathlib import Path
import os, re, subprocess

here=Path(__file__).resolve().parent
contract=here.parents[2]
modules=[p for p in contract.rglob('*.lsrk') if not {'vendor','repro','oracle'} & set(p.parts)]
bodies={p:p.read_text() for p in modules}
for probe in sorted(here.glob('*.lsrk')):
    name=re.search(r'return (\w+)\(',probe.read_text())[1]
    declared=re.compile(r'^\s*(?:pub\s+)?fn\s+'+name+r'\s*\(',re.M)
    providers=[str(p.relative_to(contract)) for p,s in bodies.items() if declared.search(s)]
    print(name,providers,flush=True)
    if providers:
        raise SystemExit('Provider found. Recheck the join and the signature.')
    check=subprocess.run([os.environ['LASER'],'check',Path('repro')/probe.name],
                         cwd=here.parent,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    print(check.stdout,end='')
    if check.returncode!=1 or 'LSR0102' not in check.stdout or name not in check.stdout:
        raise SystemExit('Unexpected diagnostic')
