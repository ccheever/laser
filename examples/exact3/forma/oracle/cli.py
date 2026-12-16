"""Exercise the CLI cache and Forma arenas with the live sibling modules."""
import hashlib
import json
from pathlib import Path
import check as c
import handoff
import shared
from vendor import stage

c.work=c.target_dir/"forma-cli"
c.stage=c.report["rung2"]
dst=c.work/"cross"
stage(dst)
sources={}
for name in ("shared.lsrk","shared/cache_tables.lsrk"):
    path=Path("../contract/cli")/name
    sources[name]=hashlib.sha256(path.read_bytes()).hexdigest()
    c.write(dst/path.name,path.read_text())
src,_=handoff.program(direct=True)
src='''from "shared.lsrk" import CliSessionCache, CliResult
from "cache_tables.lsrk" import CliCacheValue, cli_cache_owner, cli_cache_handle, cli_cache_reserve, cli_cache_apply, cli_cache_find
from "generation.lsrk" import FormaGeneration, forma_generation_create, forma_generation_bind, forma_generation_digest, forma_generation_entry, forma_generation_value
'''+src
app=json.loads((handoff.folder/'handoff.json').read_text())["app"]
code='''
	var revisions: Arena[FormaGeneration]=arena_new(0)
	var slots: Arena[CliCacheValue]=arena_new(0)
	var owner=cli_cache_owner(files: 1,designs: 2,data: 3,stats: 4)
	if not cli_cache_reserve(edit slots:,files: false): return false
	let refid=forma_generation_create(edit rows: revisions,generation: 77,source: 7,text: APP_INPUT,designs:,design: 1)
	if refid!=0: return false
	let action=CliResult(status: 0,value: 513,progress: 0,remaining: 0)
	if not cli_cache_apply(edit owner:,edit slots:,movement: action,fresh: cli_cache_handle(refid),promote: false,tick: 2): return false
	let index=cli_cache_find(slots:,index: 513).value
	if index!=refid: return false
	if forma_generation_bind(edit rows: revisions,index:,generation: 77,folds:,fold: 0,probe: probe0,results: data): return false
	if not forma_generation_bind(edit rows: revisions,index:,generation: 77,folds:,fold: 1,probe: probe1,results: data): return false
	let tables=table.as_slice().take(end)
	let t=forma_generation_entry(rows: revisions,index:,generation: 77,tables:,param: false,ordinal: 2)
	let p=forma_generation_entry(rows: revisions,index:,generation: 77,tables:,param: true,ordinal: 0)
	if t==0 or not tables.eq_at(t+40,b"lib.curve") or tables.read_u32_le(t+4)!=35: return false
	if design.read_u32_le(tables.read_u32_le(t+8)+28)!=4: return false
	if p==0 or not tables.eq_at(p+40,b"Card.gap") or tables.read_u32_le(p+12)!=probe1: return false
	let value=forma_generation_value(rows: revisions,index:,generation: 77,results: data,name: b"param.lib.Card.gap",tuple: 0)
	if value==0 or data.read_u64_le(value+16)!=0x4020000000000000: return false
	if forma_generation_value(rows: revisions,index:,generation: 78,results: data,name: b"param.lib.Card.gap",tuple: 0)!=0: return false
	var hash: FixedArray[u8,64]=fixed_new()
	if forma_generation_digest(rows: revisions,index:,generation: 77,hex: true,edit dst: hash.as_mut_slice())!=64: return false
	if not hash.as_slice().eq_at(0,b"APP_DIGEST"): return false
'''.replace("APP_INPUT",handoff.lit(app)).replace("APP_DIGEST",hashlib.sha256(app.encode()).hexdigest())
marker='\treturn folds.len==2'
assert src.count(marker)==1
src=src.replace(marker,code+marker)
caller=dst/"test_cli.lsrk"
c.write(caller,src)
data=dict(compiler_pin=c.compiler_pin(),cli=sources,caller=hashlib.sha256(src.encode()).hexdigest(),**shared.probe(caller))
assert data["compiler_pin"]==c.report["compiler_pin"]==c.compiler_pin()
c.write(Path("shared/oracle/cli.json"),json.dumps(data,indent=2)+"\n")
print(data,flush=True)
