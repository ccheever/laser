"""Omit each required field of the private layout projection in turn."""
from pathlib import Path
import json

def literal(value):
    return 'b"'+''.join(f'\\x{b:02x}' for b in json.dumps(value,separators=(',',':')).encode())+'"'

format_json = json.loads(Path('fixture/plan/tables/format.json').read_text())
needed = dict(types=['kind','fields'],fields=['ty'],slots=['owner'],mutations=['slot'],
              writes=['slot'],actions=['body'],regions=['kind','parent'],nodes=['node_type'])
fields = {t['name']:{f['name']:f['codec'] for f in t['fields']} for t in format_json['tables']}
kernel = bytes.fromhex(json.loads(Path('kernels.json').read_text())[0]['raw'])
raw = 'b"'+''.join(f'\\x{b:02x}' for b in kernel)+'"'
for i,omit in enumerate([None]+[(name,key) for name,keys in needed.items() for key in keys]):
    tables = [dict(name=t,fields=[dict(name=k,codec=fields[t][k]) for k in keys
                                  if (t,k)!=omit]) for t,keys in needed.items()]
    data = literal(dict(header=[dict(codec='string')],tables=tables))
    print(f'''pub fn test_plan_env_body_{i}() -> bool:
	facets no_gc, fuel
	var dst: Arena[u8]=arena_new(0)
	return plan_env_body(edit dst:, s: {data}, kernel: {raw})=={str(omit is None).lower()}''')
