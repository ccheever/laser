"""Read the model shader body and its inputs directly from the pinned crate."""
from pathlib import Path
import shutil
base=Path('maps/oracle').resolve()
vectors={'material':(1,0),'register':(4,796),'cube':(1,1152),'pools':(8,208),'draw':(96,1548),'boxes':(48,176),'page':(2,0),'native':(1,0)}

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
    parts=[]
    for source,marks in [('models.rs',['CLASS','STAND','STOOD','MODEL_NO_CAST']),('producer.rs',['NO_CAST','BLENDED','MIRRORED'])]:
        for name in marks:
            mark='const '+name+':'
            parts.append(mark+(src/source).read_text().split(mark,1)[1].split(';',1)[0]+';')
    for name,body in [('rigid',model),('animated',anim)]:
        body=body[body.index('let ([sun, lit], colour)'):].split('if cfg!(debug_assertions)',1)[0].rstrip()[:-1]
        body=body.replace('let s = a.assets.0.borrow();','').split('for (i, m) in s.models.iter().enumerate() {')
        assert len(body)==2
        parts.append('fn '+name+'(a:&Table,solids:&Config,m:&Model,i:usize,pass:&mut Pass,at:[usize;2],role:Role)->u32{\n'+''.join(body)+'\n given\n}')
    (work/'draw_loops.rs').write_text('\n'.join(parts))
    shutil.copy(base/'draw.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes','draw.rs','-o','draw')
    run('./draw')
    rigid=model.split('let pose = solids.drawn(posed);',1)[1].split('\n    });',1)[0]
    matrix=anim[anim.index('fn bounds_at('):anim.rindex('}')]
    (work/'bounds.rs').write_text('fn rigid(view:&ViewMath,bounds:[[f32;3];2],pose:Pose)->Option<Placed>{'+rigid+'\n}\n'+matrix)
    shutil.copy(base/'boxes.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'boxes.rs','-o','boxes')
    run('./boxes')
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
mutations += [
 ('dst[i+5]=key','dst[i+5]=key+1'),
 ('h[2]==1 or (h[4]==1 and h[5]==1)','h[2]==1 or h[5]==1'),
 ('h[4]==1 and h[5]==1','h[4]==1 and h[5]==0'),
 ('h[0]==1 and (flags&2)==0','h[0]==1 and (flags&2)!=0'),
 ('key=0x80000000|(h[9]<<8)','key=0x80000000|(h[9]<<7)'),
 ('h[4]==0 or h[6]==0','h[4]==0 and h[6]==0'),
 ('offset=2+2*h[7]+12*h[3]','offset=2+2*h[7]+11*h[3]'),
 ('offset=2+2*h[7]+12*h[2]+6','offset=2+2*h[7]+12*h[2]+5'),
 ('let blended=(cls&16)!=0','let blended=(cls&16)==0'),
 ('let declined=(cls&8)!=0','let declined=(cls&8)==0'),
 ('blended or (g3_map_shadow(h) and declined)','blended or declined'),
 ('if blended: kind=4|(cls&1)','if blended: kind=4'),
 ('if (cls&4)!=0: start=stands[i+3]','if (cls&4)==0: start=stands[i+3]'),
 ('key: key|(cls<<24)|stands[i+1]','key: key|(cls<<24)'),
 ('ready and (flags&4)==0','ready and (flags&4)!=0'),
 ('or (flags&8)!=0','or (flags&8)==0'),
 ('var slot=h[3]*2','var slot=h[3]+1'),
 ('if not colour: slot=h[2]*2+1','if not colour: slot=h[2]*2'),
 ('if kind>=4: return n','if kind>4: return n'),
 ('slot=h[21+3*h[2]]+kind','slot=h[21]+kind'),
 ('slot=h[22+3*h[3]]+kind-4','slot=h[22+3*h[3]]+kind-3'),
 ('slot=h[20+3*h[3]]+kind','slot=h[20+3*h[3]]+kind+1'),
 ('else if part!=0: return n','else if part>1: return n'),
 ('var start=w*36','var start=w*35'),
 ('var count: u32=36','var count: u32=35'),
 ('start=parts[i+1]+w*h[11]','start=parts[i+1]'),
 ('count=parts[i+2]','count=parts[i+3]'),
 ('base=parts[i+3]','base=parts[i+2]'),
 ('c>=2 and (flags&16)==0','c>2 and (flags&16)==0'),
 ('c>=2 and (flags&16)==0','c>=2 and (flags&16)!=0'),
 ('(flags&1)==0 and (h[12+2*c+w]==0','(flags&1)!=0 and (h[12+2*c+w]==0'),
 ('or (c%2==1 and not stood)','or (c%2==0 and not stood)'),
 ('let cls=64+8*c+4*w','let cls=64+4*c+8*w'),
 ('let key=(cls<<24)|(h[10]+part)','let key=(cls<<24)|h[10]'),
 ('let need=6+as_u64(stands.len)+48*as_u64(rows)','let need=7+as_u64(stands.len)+48*as_u64(rows)'),
 ('h[9]>65535','h[9]>65536'),('h[20+j]>0xffff','h[20+j]>0x10000'),
 ('parts[i*4]>5','parts[i*4]>6'),('parts[i*4+1]>0xffffffff-h[11]','parts[i*4+1]>0xffffffff')
]
mutations += [
 ('let shape=second&0xffffff','let shape=second&0xffff'),
 ('if (cls&128)!=0','if (cls&128)==0'),
 ('detail: (high>>8)&65535','detail: (high>>8)&255'),
 ('if (cls&227)!=64','if (cls&231)!=64'),
 ('completed: as_u64(high&0xffffff)','completed: as_u64(high&0xffff)'),
 ('remaining: as_u64(cls&8)','remaining: as_u64(cls&4)'),
 ('let shown=(not ready or kept)','let shown=(not ready and kept)'),
 ('or kept) and not unreported','or kept) and unreported'),
 ('if not shown: return g3_model_refuse(0)','if shown: return g3_model_refuse(0)'),
 ('if shown: return g3_model_refuse(1)','if shown: return g3_model_refuse(3)'),
 ('owner.completed<as_u64(first)','owner.completed<=as_u64(first)'),
 ('var op: u32=16','var op: u32=32'),
 ('if moving: op+=4','if moving: op+=2'),
 ('part!=0 or owner.remaining!=0','part!=0 and owner.remaining!=0'),
 ('if moving: op+=8','if moving: op+=4'),
 ('var low: f32= -0.5','var low: f32= -0.4'),
 ('var high: f32=0.5','var high: f32=0.6'),
 ('if i==8: return (low+high)*0.5','if i==8: return (low+high)*0.6'),
 ('if ((i>>j)&1)==1','if ((i>>0)&1)==1'),
 ('matrix and transform.len<12','matrix and transform.len<=12'),
 ('view.len<26 or rect.len<5','view.len<25 or rect.len<5'),
 ('gm_transform(p: g3_joint_pose(transform), point: GMV3(x: v[0]','gm_transform(p: g3_joint_pose(transform), point: GMV3(x: v[1]'),
 ('if x<rect[j]: rect[j]=x','if x>rect[j]: rect[j]=x'),
 ('if x>rect[2+j]: rect[2+j]=x','if x<rect[2+j]: rect[2+j]=x'),
 ('rect[4]=f32_from_bits(pixel[2])','rect[4]=f32_from_bits(pixel[1])'),
]
mutations += [
 ('let magenta=g3_material_new(r: 0x3f800000, g: 0, b: 0x3f800000)','let magenta=g3_material_new(r: 0x3f800000, g: 0, b: 0)'),
 ('if material: return g3_model_refuse(3)','if material: return g3_model_refuse(2)'),
 ('if seed>255: return g3_model_refuse(0)','if seed>=255: return g3_model_refuse(0)'),
 ('if seed<3: return G3Progress','if seed<=3: return G3Progress'),
 ('status: 2, detail: seed-3','status: 2, detail: seed-2'),
 ('catalogue or (at!=0 and row.completed==digest)','catalogue or (row.completed==digest)'),
 ('catalogue or (at!=0 and row.completed==digest)','catalogue or (at!=0 and row.completed!=digest)'),
 ('detail: row.detail-as_u32(row.remaining)','detail: row.detail'),
 ('if arena[commands]==0: return g3_model_refuse(9)','if arena[commands]<=1: return g3_model_refuse(9)'),
 ('arena[commands]-=1','arena[commands]-=0'),
 ('let size=as_u64(n)+4','let size=as_u64(n)+5'),
 ('let start=ga_put(edit b: dst, p: 0, v: n)','let start=ga_put(edit b: dst, p: 0, v: n+1)'),
 ('src: buf.take(n))','src: buf.take(n-1))'),
 ('completed: as_u64(arena[commands])','completed: as_u64(arena[commands])+1'),
]
