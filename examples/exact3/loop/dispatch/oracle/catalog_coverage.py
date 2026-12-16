"""Account for the validation-only cases which return before dispatch."""
import json,subprocess,sys
from pathlib import Path
from catalog_cases import cases

def verify(work):
    out=Path('oracle/catalog-cases.json')
    # A focused sibling run started after this same check's differential
    # phase may already have staged the archive and Cargo fixture.
    stamp=(work/'verified.json').stat().st_mtime_ns
    recent=all(p.exists() and p.stat().st_mtime_ns>stamp for p in [
        out,work/'catalog-cases.log',work/'unit-graph/libunits.a'])
    if not recent:
        subprocess.run([sys.executable,'-B','oracle/catalog_cases.py'],check=True)
    data=json.loads(out.read_text())
    assert set(data['passed'])==cases.keys() and data['refused']==cases
    a=json.loads((work/'adapter.json').read_text())
    s=json.loads((work/'stock.json').read_text())
    verified={}
    for group in ['hourly::platform_tests::','hourly::tier_tests::','tests::subset::']:
        stock={name for values in s['cases'].values() for name in values if name.startswith(group)}
        adapter={name for name in a['cases']['ok'] if name.startswith(group)}
        assert stock==adapter and stock<=set(s['cases']['ok'])
        assert stock
        for name in sorted(stock):
            if name in cases:
                verified[name]='units/'+cases[name]
            else:
                assert 'commands' in a['calls'].get(name,[]),name
                verified[name]='dispatch/commands'
    Path('oracle/test-routes.json').write_text(json.dumps(verified,indent=2)+'\n')
