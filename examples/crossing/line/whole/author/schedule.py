"""Static permutation and dependency checks for fit's 24-word loop."""
from pathlib import Path
import json, sys
original = json.loads(Path("fit.json").read_text())
rows = original["rows"]
order = list(range(len(rows)))
order[30:54] = [30,31,41,32,33,42,34,35,48,36,37,49,38,39,40,44,46,43,47,45,51,50,53,52]
order[56:77] = [56,58,68,60,62,69,57,59,64,66,61,63,70,71,65,67,72,73,76,74,75]
assert sorted(order)==list(range(128))
changed = [idx for idx,src in enumerate(order) if idx!=src]
source = Path('fit.lsrm').read_text().splitlines()
out = source[:]
inversions=0
for i,j in enumerate(order):
    if i!=j:
        out[rows[i]['line']-1]=source[rows[j]['line']-1]
        assert rows[i]['memory'] is None and rows[i]['edges']==[i+1]
    for k in order[:i]:
        if k>j:
            inversions+=1
            a,b=rows[j],rows[k]
            assert not set(a['writes']).intersection(b['reads']+b['writes'])
            assert not set(b['writes']).intersection(a['reads'])
print(len(changed),'word positions moved,',inversions,'order reversals, no register hazards')
out[35:37]=['\t\t// Interleave independent scalar pairs with both eight-word NEON reductions.',
            '\t\t// Form the endpoints before filling in the odd scalar widths.']
out[47]='\t\t// Complete the 12-word and 24-word prefixes in x12 and x16.'
out[66:68]=['\t\t// Start the leading vector in each half first. Broadcast the incoming',
            '\t\t// widths in parallel with the lane shuffles. Only validated values escape.']
out[80]='\t\t// Finish local prefixes and propagate the two leading vector totals.'
if len(sys.argv)==1:
    Path("fit-schedule.lsrm").write_text('\n'.join(out)+'\n')
else:
    alt=json.loads(Path("fit-schedule.json").read_text())
    assert original['clobbers']==alt['clobbers']
    assert [original['words'][s] for s in order]==alt['words']
    assert changed == [i for i,(a,b) in enumerate(zip(original['words'],alt['words'])) if a!=b]
    assert len(alt['rows'])==len(rows)
    for idx,(src,got) in enumerate(zip(order,alt['rows'])):
        expected=dict(rows[src],line=rows[idx]['line'],edges=rows[idx]['edges'])
        assert expected==got,(idx,expected,got)
    print("Full word and row permutation checked, identical declared clobbers, first difference at",min(changed))
