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

frame = dict(frame=['digest:u64','declarations:bytes32','body:bytes32'],
             declaration_prefix=['count:u8','name:string'])
print('''pub fn test_plan_env_framing() -> bool:
	facets no_gc, fuel''')
print(f'\tif not plan_env_frame({literal(frame)}): return false')
for k in frame:
    for i in range(len(frame[k])):
        incorrect = frame[k].copy()
        incorrect[i] = 'other'
        print(f'\tif plan_env_frame({literal({**frame,k:incorrect})}): return false')
print('\treturn true')

# Exercise the core directly with non-UTF8 and missing magic. A whole
# schema would stop in the JSON decoder or the root key count first.
base = json.loads(Path('case-0/input.bin').read_bytes())
absent = {k:v for k,v in base.items() if k!='magic'}
bad_magic = literal(dict(base,magic='abcd')).replace(r'\x61\x62\x63\x64',r'\x80\x62\x63\x64',1)
variable = literal(dict(base,site=[dict(name='offset',codec='string')]))
paging = literal({k:v for k,v in base.items() if k.startswith('served_paged_')})
print(f'''pub fn test_plan_env_private_core() -> bool:
	facets no_gc, fuel
	var dst: Arena[u8]=arena_new(0)
	if plan_env_core(s: {literal(absent)}, regions: 3, edit dst:): return false
	if plan_env_core(s: {literal(dict(absent,magic=12345))}, regions: 3, edit dst:): return false
	if plan_env_core(s: {bad_magic}, regions: 3, edit dst:): return false
	if dst.len!=0: return false
	if plan_env_core(s: {variable}, regions: 3, edit dst:): return false
	if dst.len==0: return false
	var page: Arena[u8]=arena_new(106)
	if plan_env_paging(s: {paging}, edit dst: page): return false
	return page.len==106 and page.at(105)==10''')
