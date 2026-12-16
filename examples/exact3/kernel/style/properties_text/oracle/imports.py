"""Replay the published selectors as real sibling imports, outside the flat join."""
import csv, hashlib, json, os, re, runpy, shutil, struct, sys
from pathlib import Path
from run import here, root
sys.argv[1:]=['build']
import check as c
from groups import group_paths

out=c.target/'properties-imports'
out.mkdir(parents=True,exist_ok=True)
with open('GROUPS.tsv') as stream:
    paths=[str(p.with_suffix('')) for g in csv.DictReader(stream,delimiter='\t')
           for p in group_paths(Path(g['group']))]
selectors=['projection','font_rows','mono','box_controls']
provider=runpy.run_path('shared/vendor.py')['module'](c.production(paths),selectors)
# The generated flat module includes its own selected frozen records.
# Resolve those declarations against the very same sibling as the
# consumer. Require byte identity before replacing each with an import.
common=[]
for record in re.finditer(r'(?m)^pub record (Ks\w+):\n(?:\t[^\n]*\n)+',Path('shared/types.lsrk').read_text()):
    if record[0] in provider:
        assert provider.count(record[0])==1
        common.append(record[1])
        provider=provider.replace(record[0],'')
assert 'KsRowValue' in common
provider='from "types.lsrk" import '+', '.join(common)+'\n'+provider
(out/'api.lsrk').write_text(provider)
shutil.copy('shared/types.lsrk',out)
shutil.copy('shared/records.lsrk',out)
shutil.copy(here.parent/'projection.lsrk',out)
replay=(here/'replay.lsrk').read_text()
text='''from "projection.lsrk" import ks_from_style_rows_request, ks_from_style_rows_take, ks_from_style_rows_finish
from "api.lsrk" import ks_control_default_size

'''+replay[replay.index('fn ks_pt_test_projection('):replay.index('@export_abi\nfn test_ks_pt_projection_refusal')]
calls=[]
n=m=0
for row in (here/'vectors.txt').read_text().splitlines():
    raw=bytes.fromhex(row.split()[1])
    kind,a,b,d,count=struct.unpack_from('<5I',raw)
    body=raw[20+a+b+d:]
    if kind==17:
        literal=''.join('\\x%02x'%x for x in body)
        calls.append(f'if not ks_pt_test_projection(b"{literal}"): return false')
        n+=1
    if kind==19:
        tag,col,em,pair=struct.unpack('<IIIQ',body)
        calls.append(f'if ks_control_default_size(kind: {tag},stored: {col},neutral: false,em: f32_from_bits({em}))!={pair}: return false')
        m+=1
assert n and m
for i in range(0,len(calls),12):
    text+=f'\n@export_abi\nfn test_import_{i}() -> bool:\n\tfacets fuel\n'
    text+=''.join('\t'+line+'\n' for line in calls[i:i+12])+'\treturn true\n'
src=out/'imports.lsrk'
src.write_text(text)
meta=c.stage
meta.update(projections=n,dimensions=m,selectors=selectors,rust_pin=c.report['rust_pin'],host=c.report['host'],
            compiler_pin=c.run('git','rev-parse','--verify',os.environ['K_PIN']+'^{commit}').strip(),
            inputs={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(out.glob('*.lsrk'))})
r=json.loads(c.run(c.laser,'test',src,'--json'))
assert r['ok'] and r['arms']==c.arms and r['passed']
meta.update(passed=r['passed'],arms=c.arms)
for arch in ('native64','wasm32'): c.verify(src,arch)
wasm=out/'imports.wasm'
c.run(c.laser,'build',src,'--target=wasm32','--release','--lean','-o',wasm,'--json')
meta['node']=json.loads(c.run('node','oracle/wasm.mjs',wasm))
assert len(meta['node'])==r['passed']
(here.parent/'imports.json').write_text(json.dumps(meta,indent=2)+'\n')
print(n,m,r['passed'])
