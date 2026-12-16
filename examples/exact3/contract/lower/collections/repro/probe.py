"""Show which upstream symbols are absent. No stubs enter the production join."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

here = Path(__file__).resolve().parent
sys.path.insert(0,str(here.parent/'oracle'))
from join import library, stage
import providers

base = here.parents[3]
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
    target = Path(tmp)/'request.lsrk'
    stage(Path(tmp))
    for name,suffix in [('envelope','account'), ('paging','paged')]:
        writer = base/'plan/account'/(name+'.lsrk')
        line = next(s for s in writer.read_text().splitlines()
                    if 'fn plan_collection_plan_from_plan_'+suffix+'(' in s)
        assert all(t in line for t in ('PlanHeader', 'PlanTable', 'PlanDeclaration', 'PlanWriteSite'))
        print(suffix, 'writer present, requires typed Plan generation',flush=True)
    code = providers.source()
    for symbol in providers.entries():
        assert 'pub fn '+symbol+'(' in code, symbol
    print(len(providers.entries()), 'pre-lowering services present',flush=True)
    for name in ['theme','builder']:
        unit = (here/(name+'.lsrk')).read_text()
        symbol = re.search(r'return (\w+)\(',unit)[1]
        pattern = re.compile(r'(?m)^(?:pub )?fn '+symbol+r'\(')
        hits = [p for p in base.rglob('*.lsrk') if 'vendor' not in p.parts
                and pattern.search(p.read_text())]
        if name=='builder' and hits==[base/'contract/lower/entry/entry.lsrk']:
            entry=hits[0].read_text()
            start=entry.index('fn cl_lower_body(')
            body=entry[start:entry.index('\n\n',start)]
            assert body.startswith('fn cl_lower_body(edit state: ClCliBuild, edit job: ClPlanLowering, live: ClCheckedJob, phase: u32, ok, errors: bool)')
            assert re.findall(r'\b(\w+)\(',body)==['cl_lower_body','cl_cli_build_reply']
            print('entry has the phase reply, still requires a populated typed Plan',flush=True)
            continue
        if hits:
            raise SystemExit(f'producer available, recheck {name} in {hits}')
        target.write_text(library()+'\n'+unit)
        check = subprocess.run([os.environ['LASER'],'check',target.name],cwd=tmp,
                               stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        print(name, check.stdout[:300],flush=True)
        if not (check.returncode and 'LSR0102' in check.stdout and symbol in check.stdout):
            raise SystemExit(f'unexpected result for {symbol}')
