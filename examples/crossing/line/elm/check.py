"""Extra packaging checks for the selected build. Never changes an artifact."""
from pathlib import Path
import sys,json
d=Path(sys.argv[1])
r=json.loads((d/'selection.json').read_text())
assert set(r['selected'])=={'elm.scan','elm.finish'}
e=next(m for m in r['modules'] if m['module']=='elm')
assert e['lean_ir']=={'approved':52,'total':52}
assert e['checks_emitted']==0 and not e['portable_obligations']
m=json.loads((d/'elm.portable.json').read_text())['fn_masks']
assert all(f['cutpoints_ok'] for f in m)
assert {f['fn_id']:len(f['certified_ens']) for f in m if f['certified_ens']}=={1:2,2:5,3:7,5:1}
expected={
    'scan':'8b030023 8b0900a9 8b010101 8b030103 8b050065 8b090069',
    'finish':'8b0b014b 8b080188 8b0a012a 8b0b012b 8b0c016c 8b080168'
}
for s in e['assembly']['selections']:
    assert [int(w,16) for w in s['words']]==[int(w,16) for w in expected[s['function']].split()]
loop=r['native']['loop_words']
assert loop['instructions']<=31 and loop['caller']=='elm.fit'
assert [p['provider'] for p in loop['packets']]==['elm.scan','elm.finish']
assert {v['symbol'] for v in r['native']['object_leaves']}=={'_elm_fit','_elm_hit'}
print('Checked both modeled word sequences, loop selection, call-free entries and all 52 portable sites')
