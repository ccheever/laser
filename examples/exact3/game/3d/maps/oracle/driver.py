"""Read the model shader body and its inputs directly from the pinned crate."""
from pathlib import Path
import shutil
base=Path('maps/oracle').resolve()
vectors={'material':(1,0),'register':(4,796),'cube':(1,1152),'pools':(8,208)}

def harvest(run,work,src,flags,update):
    model=(src/'model_draw.rs').read_text()
    (work/'surface.rs').write_text(model[model.index('fn material_text('):model.index('pub(super) fn report(')])
    for name in ['text.rs','lit.wgsl','model.wgsl','model_sampling.wgsl']:shutil.copy(src/name,work)
    shutil.copy(base/'observe.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'observe.rs','-o','observe')
    run('./observe')
    assets=(src/'models.rs').read_text()
    parts=[]
    for mark,close in [('const POOLS:','];'),('fn pool_shape(','\n}'),('fn pool_format(','\n}'),('fn white_block(','\n}')]:
        start=assets.index(mark)
        parts.append(assets[start:assets.index(close,start)+len(close)])
    parts.append(model[model.index('fn register_pools('):model.index('\n}',model.index('fn register_pools('))+2])
    anim=model.split('pub(super) mod animated {',1)[1]
    dispatch=anim[anim.index('        let model = |'):anim.index('        let motion =')]+ 'let pipeline=|p|p;\n'+anim[anim.index('        for kind in 0..4'):anim.index('    pub(in crate::producer::models) fn draw')]
    parts.append('fn dispatch(a:&mut Table,solids:&Config,sockets:bool){\n'+dispatch.replace('a.motion.animation().borrow().sockets()', 'sockets'))
    (work/'registration.rs').write_text('\n'.join(parts))
    shutil.copy(base/'register.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'register.rs','-o','register')
    run('./register')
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
mutations += [
 ('if registered: return GD_NONE','if not registered: return GD_NONE'),
 ('not moving or not selection','not moving and not selection'),
 ('if sockets: return 2','if sockets: return 1'),
 ('if indices>0x7fffffff','if indices>=0x7fffffff'),
 ('target: parts, offset: 0','target: parts+1, offset: 0'),
 ('count: 2*indices','count: indices'),
 ('i>=8: return g3_map_end()','i>8: return g3_map_end()'),
 ('generation: anisotropy, op: 3','generation: anisotropy+1, op: 3'),
 ('target: i-6','target: i-5'),
 ('q.serial=as_u64(i)+2','q.serial=as_u64(i)+3'),
 ('q.generation=9+i%3','q.generation=8+i%3'),
 ('q.generation=1','q.generation=2'),
 ('let half: u32=0x3f000000','let half: u32=0x3f800000'),
 ('vertices[9*i+j]=v[7*i+j]','vertices[9*i+j]=v[7*i]'),
 ('vertices[9*i+7]=0','vertices[9*i+7]=1'),
 ('vertices[9*i+8]=0','vertices[9*i+8]=1'),
 ('indices[37+3*i]=ix[3*i+2]','indices[37+3*i]=ix[3*i+1]'),
 ('indices[38+3*i]=ix[3*i+1]','indices[38+3*i]=ix[3*i]'),
 ('at[2]=16','at[2]=12'),('at[4]=12','at[4]=8'),('at[5]=18','at[5]=16'),
 ('if shadows: modes=2','if shadows: modes=1'),
 ('depth=step%8>=4','depth=step%8>4'),
 ('kind=step%4','kind=step%3'),
 ('sun=(step-8*modes)/2','sun=(step-8*modes)/3'),
 ('kind=4+step%2','kind=3+step%2'),
 ('sun=(step-10*modes)/2','sun=(step-10*modes)/3'),
 ('depth=step%2==1','depth=step%2!=1'),
 ('not sockets or step>=24*modes','not sockets or step>24*modes'),
 ('sun=(step-12*modes)/12','sun=(step-12*modes)/13'),
 ('depth=step%12>=6','depth=step%12>6'),
 ('if depth and kind>3: kind=3','if depth and kind>3: kind=2'),
 ('if sun==1: flags=2','if sun==1: flags=1'),
 ('entry=1+kind/2+3*sun','entry=1+kind/2+2*sun'),
 ('if sun==1: flags=1','if sun==1: flags=0'),
 ('if kind>=4: flags+=28','if kind>=4: flags+=24'),
]
