"""An entry must be sensitive to its K result even with every trace event present."""
import json, os, subprocess
from pathlib import Path
here=Path(__file__).parent
mapping={op:symbol for op,symbol,edit in map(str.split,(here/'perturb.txt').read_text().splitlines())}
entries=[line.split()[0] for line in (here/'dispatch.txt').read_text().splitlines()]
assert entries==list(mapping)
expected=Path("stock.answers").read_bytes()
assert expected and expected==Path("linked.answers").read_bytes()
def responds(result,op):
    marker=f'PAGES_CHANGED {op} {mapping[op]}'.encode()
    assert marker in result.stderr.splitlines(), ('no response changed',op,result.stderr[-500:])
    if result.returncode:
        assert result.returncode==101 and b'panicked at' in result.stderr,(op,result.returncode,result.stderr[-500:])
        return 'panic'
    return 'different' if result.stdout!=expected else 'unchanged'

observed={}
for op in entries:
    result=subprocess.run(['./linked-dispatch'],env=dict(os.environ,PAGES_TRACE='challenge',PAGES_CHALLENGE=op),
                          capture_output=True,timeout=120)
    effect=responds(result,op)
    assert effect!='unchanged', ('K reply ignored',op)
    control=subprocess.run(['./ignore-'+op],capture_output=True,timeout=120)
    assert ('IGNORED '+op+' ').encode() in control.stderr
    assert responds(control,op)=='unchanged',('stock bypass escaped',op)
    observed[op]=dict(symbol=mapping[op],effect=effect,ignored_stock_refused=True)
    print('refused called-and-ignored K answer',op,effect,flush=True)
Path('causal.json').write_text(json.dumps(observed,indent=2)+'\n')
