"""Read the model shader body and its inputs directly from the pinned crate."""
from pathlib import Path
import shutil
base=Path('maps/oracle').resolve()
vectors={'material':(1,0)}

def harvest(run,work,src,flags,update):
    model=(src/'model_draw.rs').read_text()
    (work/'surface.rs').write_text(model[model.index('fn material_text('):model.index('pub(super) fn report(')])
    for name in ['text.rs','lit.wgsl','model.wgsl','model_sampling.wgsl']:shutil.copy(src/name,work)
    shutil.copy(base/'observe.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'observe.rs','-o','observe')
    run('./observe')
    for name,(n,size) in vectors.items():
        data=(work/(name+'.bin')).read_bytes()
        if size:assert len(data)==n*size,(name,len(data))
        p=base/(name+'.hex')
        if update:p.write_text(''.join(data[i:i+64].hex()+'\n' for i in range(0,len(data),64)))
        assert data==bytes.fromhex(p.read_text()),'map drift in '+name

def cases(info,literal):
    info['vectors']={}
    code=''
    for name,(n,size) in vectors.items():
        data=bytes.fromhex((base/(name+'.hex')).read_text())
        if size:assert len(data)==n*size
        code+=literal('G3_MAP_'+name.upper(),data)
        info['vectors'][name]=n
    return code+'\n'+(base/'replay.lsrk').read_text()

mutations=[]
mutations += [
 ('if first==GD_NONE or end==GD_NONE or end<first','if first!=GD_NONE or end==GD_NONE or end<first'),
 ('let body=src.take(end).tail(first)','let body=src.take(end).tail(first+1)'),
 ('pat: b"lit_vertex", to: b"model_vertex"','pat: b"lit_vertex", to: b"lit_vertex"'),
 ('@location(3) uv: vec2f','@location(2) uv: vec2f'),
 ('0x80000000u) != 0u);\\n    out.uv','0x40000000u) != 0u);\\n    out.uv'),
 ('out.uv = uv;','out.uv = xy;'),
 ('to: b"model_missing_vertex"','to: b"model_missing_vertEx"'),
 ('to: b"out.material = 1u;"','to: b"out.material = 0u;"'),
 ('to: b"out.over = 0u;"','to: b"out.over = 1u;"'),
 ('@location(5) @interpolate(flat) over: u32','@location(6) @interpolate(flat) over: u32'),
 ('let m = model_surface(in);','let m = model_surface(xx);'),
 ('model_picture(in).rgb','model_picture(in).bgr'),
 ('model_normal(in, front, m[5].x, m[6].x)','model_normal(in, front, m[6].x, m[5].x)'),
 ('l[4].w * m[5].w;','l[4].w * m[6].w;'),
 ('model_picture(in).a','model_picture(in).x'),
 ('at: n, src: model)','at: n, src: model.take(0))'),
 ('at: n, src: sampling)','at: n, src: sampling.take(0))'),
]
