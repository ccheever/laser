"""Compare producer commands with the pinned crate and private bodies."""
from pathlib import Path
import shutil
base=Path('producer/oracle').resolve()
vectors={'shaders':(48,0),'shadow':(96,24),'mip':(16,12),'mesh':(20,32)}
def harvest(run,work,src,flags,update):
    raw=(src/'faults.rs').read_text()
    rows=raw.split('for (fault, from, to) in [',1)[1].split('] {',1)[0]
    (work/'diagnostics.rs').write_text(raw+'\nfn entries()->Vec<(SolidsFault,&\'static str,&\'static str)>{vec!['+rows+']}\n')
    shutil.copy(base/'observe.rs',work)
    run('rustc','--edition=2021','-O','-C','debug-assertions=yes','-C','overflow-checks=yes',*flags,'observe.rs','-o','observe')
    run('./observe')
    for name,(n,size) in vectors.items():
        data=(work/(name+'.bin')).read_bytes()
        if size:assert len(data)==n*size,(name,len(data))
        p=base/(name+'.hex')
        if update:p.write_text(''.join(data[i:i+64].hex()+'\n' for i in range(0,len(data),64)))
        assert data==bytes.fromhex(p.read_text()),'producer drift in '+name

def cases(info,literal):
    info['vectors']={}
    code=''
    for name,(n,size) in vectors.items():
        data=bytes.fromhex((base/(name+'.hex')).read_text())
        if size:assert len(data)==n*size
        code+=literal('G3_PRODUCER_'+name.upper(),data)
        info['vectors'][name]=n
    return code+'\n'+(base/'replay.lsrk').read_text()

mutations=[]
mutations += [
 ('if tag>=48: return flags','if tag>48: return flags'),
 ('flags|(as_u64(1)<<tag)','flags&(as_u64(1)<<tag)'),
 ('development and tag<48','development or tag<48'),
 ('if gd_find(src:, pat: before)==GD_NONE','if gd_find(src:, pat: before)!=GD_NONE'),
 ('if host: n=gd_replace','if not host: n=gd_replace'),
 ('if n==GD_NONE: return G3Progress(status: 1, detail: 0, completed: 0, remaining: 0)','if n==GD_NONE: return G3Progress(status: 9, detail: 0, completed: 0, remaining: 0)'),
 ('n==GD_NONE or n>dst.len: return G3Progress(status: 2, detail: tag','n==GD_NONE or n>dst.len: return G3Progress(status: 1, detail: tag'),
]
for i in range(27):
    key=f'if i=={i}: return g3_solids_replace'
    mutations.append((key,key.replace(f'=={i}:','==99:')))
mutations += [
 ('state[6]=0x3f800000','state[6]=0'),
 ('state[7]=1\n\tstate[10]=1','state[7]=2\n\tstate[10]=1'),
 ('return not registered','return registered'),
 ('op==0 or op>10','op==0 or op>=10'),
 ('if op==4: state[10]=0','if op==4: state[10]=1'),
 ('op==7 or op==8','op==7 and op==8'),
 ('old!=0 and (op==3','old==0 and (op==3'),
 ('bias< -4.0','bias<= -4.0'),
 ('or bias>0.0: return GD_NONE','or bias>=0.0: return GD_NONE'),
 ('gm_powf(x: 2.0, y: bias)','gm_powf(x: 1.0, y: bias)'),
 ('s.cascades<1 or s.cascades>3','s.cascades<1 or s.cascades>=3'),
 ('s.size<16: return 0','s.size<=16: return 0'),
 ('not g3_values_finite(s.distance) or','false or'),
 ('f32_from_bits(s.distance)<=0.0','f32_from_bits(s.distance)<0.0'),
 ('if s.quality==0: return 1','if s.quality==0: return 2'),
 ('radius<f32_from_bits(g3_sun_constant(1))','radius<=f32_from_bits(g3_sun_constant(1))'),
 ('radius>f32_from_bits(g3_sun_constant(2))','radius>=f32_from_bits(g3_sun_constant(2))'),
 ('2.0*f32_from_bits(g3_cascade_room(s))>=','2.0*f32_from_bits(g3_cascade_room(s))>'),
 ('state[2]>=0x1000000','state[2]>0x1000000'),
 ('ix.len==0 or ix.len%3!=0','ix.len==0 and ix.len%3!=0'),
 ('ix[j]>=n: return g3_solids_bad','ix[j]>n: return g3_solids_bad'),
 ('not g3_values_finite(v[i*7+j])','g3_values_finite(v[i*7+j])'),
 ('length<low*low or length>high*high','length<=low*low or length>high*high'),
 ('length>high*high: return g3_solids_bad','length>=high*high: return g3_solids_bad'),
 ('state[4]+=ix.len','state[4]+=n'),
 ('state[5]+=n\n\treturn G3Progress','state[5]+=ix.len\n\treturn G3Progress'),
 ('if m.alpha==1: cutoff=m.cutoff','if m.alpha==0: cutoff=m.cutoff'),
 ('if not g3_check(m:, cutoff:): return GD_NONE','if g3_check(m:, cutoff:): return GD_NONE'),
 ('if m.alpha==2: state[8]=1','if m.alpha==1: state[8]=1'),
 ('m.pattern>=9 and m.pattern<=11','m.pattern>9 and m.pattern<=11'),
 ('m.pattern<=11: state[9]=1','m.pattern<11: state[9]=1'),
 ('if fits[at]==view:','if fits[at]!=view:'),
 ('f32_from_bits(fits[at+1+j])!=f32_from_bits(key[j])','fits[at+1+j]!=key[j]'),
 ('if fits.len-at<71:','if fits.len-at<=71:'),
 ('if changed or again: calls+=1','if changed and again: calls+=1'),
 ('if not keep and fits[at]==view','if keep and fits[at]==view'),
 ('fits[1+used*71+j]=fits[at+j]','fits[1+used*71+j]=0'),
 ('7-as_u32((flags>>23)&7)','7-as_u32((flags>>22)&7)'),
 ('gm_v3_unit(gm_v3_neg(d)), at: 0, edit dst:','gm_v3_unit(d), at: 0, edit dst:'),
]
mutations += [
 ('fits.len-at<49','fits.len-at<=49'),
 ('present and matrices.len<48','present and matrices.len<=48'),
 ('fits[at+1+j]=f32_to_bits(matrices[j])','fits[at+1+j]=0'),
 ('if fits[at]==0: return 0','if fits[at]!=0: return 0'),
]
