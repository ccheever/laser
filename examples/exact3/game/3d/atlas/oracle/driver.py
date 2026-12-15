"""Harvest the pinned local shadow implementation in a disposable client."""
from pathlib import Path
import shutil
base=Path('atlas/oracle').resolve()
vectors={'config':(64,24),'listing':(1,20),'text':(12,0),'fit':(24,2840)}
def harvest(run,work,src,flags,update):
    raw=(src/'local_shadows.rs').read_text()
    fields=raw[raw.index('pub(crate) const ATLAS_NAME:'):raw.index('static DEPTH_NAMES:')].replace('components! { looks: [LampShadow] }','')
    body=raw.split('text: |state, cascades, out| {',1)[1].split('\n    },',1)[0]
    (work/'definitions.rs').write_text(fields+'\nfn emit(state:&State,cascades:u32,out:&mut String){'+body+'}\n')
    for name in ['local_shadows.wgsl','text.rs']:shutil.copy(src/name,work)
    state=raw[raw.index('const TILE_BYTES:'):raw.index('#[doc(hidden)]\npub struct Hooks')]
    fit=raw[raw.index('fn perspective_reverse_z('):raw.index('macro_rules! local_shadows_impl')]
    (work/'fit.rs').write_text(state+fit)
    shutil.copy(base/'observe.rs',work)
    run('rustc','--edition=2021','-O','-C','debug-assertions=yes','-C','overflow-checks=yes',*flags,'observe.rs','-o','observe')
    run('./observe')
    for name,(n,size) in vectors.items():
        data=(work/(name+'.bin')).read_bytes()
        if size:assert len(data)==n*size,(name,len(data))
        p=base/(name+'.hex')
        if update:p.write_text(''.join(data[i:i+64].hex()+'\n' for i in range(0,len(data),64)))
        assert data==bytes.fromhex(p.read_text()),'atlas drift in '+name

def cases(info,literal):
    info['vectors']={}
    code=''
    for name,(n,size) in vectors.items():
        data=bytes.fromhex((base/(name+'.hex')).read_text())
        if size:assert len(data)==n*size
        code+=literal('G3_ATLAS_'+name.upper(),data)
        info['vectors'][name]=n
    return code+'\n'+(base/'replay.lsrk').read_text()

mutations=[]
mutations += [
 ('gd_fnv1a(b"LampShadow")','gd_fnv1a(b"LampShade")'),
 ('name: b"local.atlas"','name: b"local.axlas"'),
 ('atlas_size: 1024, tile_size: 256','atlas_size: 1024, tile_size: 255'),
 ('field==0: x.atlas_size','field==1: x.atlas_size'),
 ('field==1: x.tile_size','field==0: x.tile_size'),
 ('field==2: x.max_tiles','field==4: x.max_tiles'),
 ('field==3: x.bias','field==2: x.bias'),
 ('field==4: x.normal_bias','field==0: x.normal_bias'),
 ('n>=8 and n<=limit','n>8 and n<=limit'),
 ('n<=limit and (n&(n-1))','n<limit and (n&(n-1))'),
 ('(n&(n-1))==0','(n&(n-1))!=0'),
 ('if not lamps: return 5','if lamps: return 5'),
 ('limit: 2048): return 1','limit: 1024): return 1'),
 ('limit: 8192) or c.atlas_size','limit: 4096) or c.atlas_size'),
 ('c.atlas_size<c.tile_size','c.atlas_size<=c.tile_size'),
 ('c.max_tiles<1','c.max_tiles<=1'),
 ('c.max_tiles>64','c.max_tiles>=64'),
 ('c.max_tiles>grid*grid','c.max_tiles>=grid*grid'),
 ('not g3_values_finite(c.bias)','false'),
 ('f32_from_bits(c.bias)<0.0','f32_from_bits(c.bias)<=0.0'),
 ('not g3_values_finite(c.normal_bias)','false'),
 ('f32_from_bits(c.normal_bias)<0.0','f32_from_bits(c.normal_bias)<=0.0'),
 ('index>count or g3_atlas_validate','index>=count or g3_atlas_validate'),
 ('count>3 or index>count','count>=3 or index>count'),
 ('q.count=c.max_tiles*96','q.count=c.max_tiles*92'),
 ('if index==count:', 'if index!=count:'),
 ('count==0: q.serial=1','count!=0: q.serial=1'),
 ('cascades>3 or seed>2','cascades>=3 or seed>2'),
 ('if cascades==0:\n\t\tn=gd_copy','if cascades!=0:\n\t\tn=gd_copy'),
 ('weight * lit_local_shadow','weight + lit_local_shadow'),
 ('if seed==1: return gd_replace','if seed==0: return gd_replace'),
 ('if seed==2: return gd_replace','if seed==0: return gd_replace'),
]

mutations += [
 ('if not enabled or tag>1: return G3LocalShadowFault','if enabled or tag>1: return G3LocalShadowFault'),
 ('G3LocalShadowFault(tag: tag+1)','G3LocalShadowFault(tag: tag+2)'),
 ('if enabled: return current','if not enabled: return current'),
 ('keys[a+k]<keys[b+k]','keys[a+k]>keys[b+k]'),
 ('keys[a+k]>keys[b+k]','keys[a+k]<keys[b+k]'),
 ('if l<r: return 0','if l>r: return 0'),
 ('if l>r: return 2','if l<r: return 2'),
 ('if na<nb: return 0','if na>nb: return 0'),
 ('if na>nb: return 2','if na<nb: return 2'),
 ('if keys[a+7]<keys[b+7]','if keys[a+7]>keys[b+7]'),
 ('if keys[a+7]>keys[b+7]','if keys[a+7]<keys[b+7]'),
 ('bank[4+dst*25+j]=bank[4+src*25+j]','bank[4+dst*25+j]=0'),
 ('not g3_values_finite(radius) or','false or'),
 ('f32_from_bits(radius)<=0.05','f32_from_bits(radius)<0.05'),
 ('not g3_values_finite(outer) or','false or'),
 ('f32_from_bits(outer)>f32_from_bits(G3_MAX_SPOT_OUTER)','f32_from_bits(outer)>=f32_from_bits(G3_MAX_SPOT_OUTER)'),
 ('let roll=bank[1]==0','let roll=bank[1]!=0'),
 ('bank[2]!=lo or bank[3]!=hi','bank[2]==lo or bank[3]!=hi'),
 ('bank[3]!=hi','bank[3]==hi'),
 ('keys[8*i+1]==view','keys[8*i+1]!=view'),
 ('bank[a+5+j]=bank[a+15+j]','bank[a+5+j]=0'),
 ('if not forget:\n\t\tbank[1]=1','if forget:\n\t\tbank[1]=1'),
 ('part: kind!=3','part: kind==3'),
 ('if reset: bank[a+5+j]','if not reset: bank[a+5+j]'),
 ('if edits[row+1]==0','if edits[row+1]!=0'),
 ('if reset or not found: bank[a+5+j]','if reset and not found: bank[a+5+j]'),
 ('bank[a+2]=edits[row+2]','bank[a+2]=edits[row+3]'),
 ('bank[a+3]=edits[row+3]','bank[a+3]=edits[row+2]'),
 ('bank[a+4]=0\n\t\tif bank[a+1]==0','bank[a+4]=1\n\t\tif bank[a+1]==0'),
 ('marker=bank[a]','marker=count'),
 ('if err!=0: return err\n\t\t\tbank[a+4]=1','if err==0: return err\n\t\t\tbank[a+4]=1'),
 ('row[4]!=0 and (not scoped','row[4]==0 and (not scoped'),
 ('not scoped or owner_view==view','not scoped or owner_view!=view'),
 ('if fresh or pending.len!=previous.len','if not fresh or pending.len!=previous.len'),
 ('not previous.eq_at(0,pending)','previous.eq_at(0,pending)'),
 ('if response==1: return 2\n\tvar pos','if response==1: return 1\n\tvar pos'),
 ('if response==2:\n\t\tif matrix.len','if response!=2:\n\t\tif matrix.len'),
 ('g3_atlas_point(m: matrix, v: up)','g3_atlas_point(m: matrix, v: right)'),
 ('gm_cross(a: forward, b: up))\n\t\tup=gm_v3_unit','gm_cross(a: up, b: forward))\n\t\tup=gm_v3_unit'),
 ('g3_lamp_endpoint(pair: row, i: 15)','g3_lamp_endpoint(pair: row, i: 5)'),
 ('right=gm_q_rotate(q: p.q, v: right)','right=gm_q_rotate(q: p.q, v: up)'),
 ('up=gm_q_rotate(q: p.q, v: up)','up=gm_q_rotate(q: p.q, v: right)'),
 ('forward=gm_q_rotate(q: p.q, v: forward)','forward=gm_q_rotate(q: p.q, v: up)'),
 ('gm_v3_length_squared(d)*1000.0','gm_v3_length_squared(d)*100.0'),
 ('if exp==255 and (v&0x7fffff)!=0: return 0','if exp==255 and (v&0x7fffff)!=0: return 1'),
 ('if exp>=191: return 0xffffffffffffffff','if exp>=191: return 1'),
 ('return sig<<(exp-150)','return sig<<(exp-149)'),
 ('if face%2!=0: v= -1.0','if face%2==0: v= -1.0'),
 ('if face<2: return GMV3','if face<=2: return GMV3'),
 ('if face<4: return GMV3','if face<=4: return GMV3'),
 ('m[4+r]=f32_to_bits(v.y*scale)','m[4+r]=f32_to_bits(v.z*scale)'),
 ('var near=far*0.01','var near=far*0.02'),
 ('if near<0.02: near=0.02','if near<0.02: near=0.01'),
 ('if near>0.15: near=0.15','if near>0.15: near=0.16'),
 ('1.0/(1.0+2.0*texel)','1.0/(1.0+1.0*texel)'),
 ('focal=1.0/gm_tan(fov*0.5)','focal=1.0/gm_tan(fov*0.4)'),
 ('if face==2 or face==3: up=g3_atlas_axis(face+2)','if face==2: up=g3_atlas_axis(face+2)'),
 ('let a= -near/(far-near)','let a=near/(far-near)'),
 ('let b=(far*near)/(far-near)','let b=(far*near)/(far+near)'),
 ('slot%grid*tile','slot/grid*tile'),
 ('slot/grid*tile','slot%grid*tile'),
 ('m[20]=c.bias','m[20]=c.normal_bias'),
 ('m[21]=c.normal_bias','m[21]=c.bias'),
 ('m[22]=f32_to_bits(texel)','m[22]=f32_to_bits(inv)'),
 ('if last<d or (last==d','if last>d or (last==d'),
 ('last==d and lights[work[prev]]<=lights[p]','last==d and lights[work[prev]]>=lights[p]'),
 ('var needed: u32=6','var needed: u32=5'),
 ('if lights[p+1]==2: needed=1','if lights[p+1]==2: needed=2'),
 ('if used+needed>cap:','if used+needed>=cap:'),
 ('dropped+=1\n\t\t\tcontinue','dropped+=2\n\t\t\tcontinue'),
 ('if work[a-3]<=lights[p]','if work[a-3]>=lights[p]'),
 ('work[a+2]=f32_to_bits(g3_cluster_float(needed))','work[a+2]=f32_to_bits(g3_cluster_float(used))'),
 ('work[0]=placed','work[0]=used'),
]

mutations += [
 ('cam.len<3 or lights.len%16!=0', 'cam.len<3 and lights.len%16!=0'),
]
