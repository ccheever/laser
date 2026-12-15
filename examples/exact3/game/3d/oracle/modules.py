"""Stage individual source modules. Keep the provider's f32 record with its caller."""
import re, shutil, json
from pathlib import Path

def modules(work,run,laser,code):
    shutil.copy('types.lsrk',work)
    # game data stores mutable GDReader locally. The math vector has f32
    # fields. Neither is a public fixed-integer schema for sibling imports.
    util=code.split(Path('types.lsrk').read_text(),1)[0]
    base,tail=util.split('pub fn gd_fnv(',1)
    digest,tail=('pub fn gd_fnv('+tail).split('const GD_NONE:',1)
    codec,math=('const GD_NONE:'+tail).split('record GMV3:',1)
    (work/'digest.lsrk').write_text(digest)
    parts={'text':base,'lib':'from "digest.lsrk" import gd_fnv1a\n',
           'data':'from "digest.lsrk" import gd_fnv1a\n'+codec,
           'encode':'record GMV3:'+math,
           'finishes':'from "lib.lsrk" import g3_override_default\n'}
    for name,pre in parts.items():
        text=Path(f'values/{name}.lsrk').read_text()
        imports=''.join(re.findall(r'(?m)^from .*\n',text))
        (work/(name+'.lsrk')).write_text(imports+pre+'\n'+text[len(imports):])
    shutil.copy('sun/shadow_quality.lsrk',work)
    (work/'graph.lsrk').write_text('''from "types.lsrk" import G3Material, G3Override, G3Shadows
from "lib.lsrk" import g3_material_new, g3_shadows_new, g3_shadows_quality, g3_shadows_filter_radius
from "shadow_quality.lsrk" import g3_cascade_room, g3_sun_constant
from "finishes.lsrk" import g3_finish, g3_override_apply
from "encode.lsrk" import g3_check, g3_encode
from "text.lsrk" import g3_keep
from "data.lsrk" import g3_override_width, g3_override_encode

@export_abi
pub fn test_g3_graph() -> bool:
	var dst: FixedArray[u8, 128]=fixed_new()
	let standard=g3_shadows_new()
	if g3_cascade_room(standard)!=0x40a00000: return false
	let high=g3_shadows_quality(value: standard, quality: 1)
	let limit=g3_shadows_filter_radius(value: high, filter_radius: g3_sun_constant(2))
	if g3_cascade_room(limit)!=0x41140000: return false
	let v=g3_finish(0)
	let m=g3_material_new(r: 0, g: 0, b: 0)
	let applied=g3_override_apply(over: v, material: m)
	if not g3_check(m: applied, cutoff: 0): return false
	if applied.base_r!=v.base_r: return false
	if g3_override_width(0)!=4: return false
	if g3_encode(m: applied, edit dst: dst.as_mut_slice().take_mut(127)): return false
	if not g3_encode(m: applied, edit dst: dst.as_mut_slice()): return false
	if dst.as_slice().read_u32_le(0)!=v.base_r or dst.as_slice().read_u32_le(4)!=v.base_g: return false
	if g3_override_encode(v:, edit dst: dst.as_mut_slice().take_mut(39))!=0: return false
	if g3_override_encode(v:, edit dst: dst.as_mut_slice().take_mut(40))!=40: return false
	if dst[0]!=1 or dst.as_slice().read_u32_le(1)!=v.base_r: return false
	return g3_keep(src: b"x", edit dst: dst.as_mut_slice())==2 and dst[0]==120 and dst[1]==10
''')
    result=json.loads(run(laser,'test','graph.lsrk','--json'))
    assert result['ok'] and result['passed']==1
    run(laser,'build','graph.lsrk','--release','--lean','--target=wasm32','-o','graph.wasm')
    run('node',Path('oracle/wasm.mjs').resolve(),'laser_test_g3_graph','--graph')
    result['wasm']=1
    result['imported_encoders']=['g3_encode','g3_override_encode']
    result.pop('elapsed_ms',None)
    return result
