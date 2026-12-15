"""Compare producer commands with the pinned crate and private bodies."""
from pathlib import Path
import shutil
base=Path('producer/oracle').resolve()
vectors={'shaders':(48,0),'shadow':(96,24),'mip':(16,12),'mesh':(20,32),'lights':(16,128),'classes':(12,4),'integral':(53,104),'parts':(1,24)}
def harvest(run,work,src,flags,update):
    raw=(src/'faults.rs').read_text()
    rows=raw.split('for (fault, from, to) in [',1)[1].split('] {',1)[0]
    (work/'diagnostics.rs').write_text(raw+'\nfn entries()->Vec<(SolidsFault,&\'static str,&\'static str)>{vec!['+rows+']}\n')
    producer=(src/'producer.rs').read_text()
    enc=(src/'encode.rs').read_text()
    lamps=producer[producer.index('    pub(crate) fn lights('):producer.index("    /// Makes the record of")]
    encode=enc[enc.index('pub(crate) fn bytes('):enc.index('fn refuse_light(')]
    classification=producer[producer.index('fn class(m:'):]
    (work/'reference.rs').write_text(encode+'impl Lighting {\n'+lamps+'}\n'+classification)
    shutil.copy(src.parent/'tests/integral/mod.rs',work/'integral.rs')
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
mutations += [
 ('flags&(as_u64(1)<<22)','flags&(as_u64(1)<<21)'),
 ('if enabled and scale.len>=3','if not enabled and scale.len>=3'),
 ('return key&0xfbffffffffffffff','return key'),
 ('if m.alpha==1: bits=bits|2','if m.alpha==2: bits=bits|2'),
 ('if m.casts==0: bits=bits|8','if m.casts!=0: bits=bits|8'),
 ('if m.alpha==2: bits=bits|16','if m.alpha==2: bits=bits|8'),
 ('depth and kind>=2','depth and kind>2'),
 ('((flags>>27)&1)==0','((flags>>27)&1)!=0'),
 ('not depth and local: op=op|2','not depth and not local: op=op|2'),
 ('entry.len==10 and entry.eq_at','entry.len!=10 and entry.eq_at'),
 ('if not hot and ((flags>>47)&1)==0','if not hot or ((flags>>47)&1)==0'),
 ('(kind&1)==0 or ((flags>>5)&1)!=0','(kind&1)==0 and ((flags>>5)&1)!=0'),
 ('i==2 and mip!=0x3f800000','i==2 or mip!=0x3f800000'),
 ('ops[n]=11','ops[n]=10'),
 ('ops[n]=13','ops[n]=12'),
 ('let beam=GMV3(x: f32_from_bits(sun.dx)','let beam=GMV3(x: f32_from_bits(sun.dy)'),
 ('w[11]=fill.illuminance','w[11]=fill.blue'),
 ('w[7]=env.sun_disc','w[7]=env.ambient'),
 ('w[27]=env.falloff','w[27]=env.ambient'),
 ('w[29]=mip','w[29]=radius'),
 ('w[31]=g3_sun_constant(3)','w[31]=radius'),
 ('scale: 255.0, low: 0.0, high: 255.0','scale: 127.0, low: 0.0, high: 255.0'),
 ('return second&0xffffff','return second&0xffff'),
 ('if blended: kind=4|(cls&1)','if blended: kind=4'),
 ('((flags>>34)&1)==0','((flags>>34)&1)!=0'),
 ('if (cls&4)!=0: q.first=held[1]','if (cls&4)==0: q.first=held[1]'),
 ('q.offset=q.serial+(as_u64(1)<<32)','q.offset=q.serial+(as_u64(1)<<31)'),
 ('q.count=held[2]','q.count=held[1]'),
 ('((flags>>14)&1)!=0: op=2','((flags>>14)&1)==0: op=2'),
 ('if row: op=op|4','if row: op=op|1'),
 ('if matches[i]!=0: return G3Progress','if matches[i]==0: return G3Progress'),
 ('let plain=mask==0 and not glow','let plain=mask==0 or not glow'),
 ('((flags>>15)&1)==0','((flags>>15)&1)!=0'),
 ('if own: return op|8','if own: return op|16'),
 ('if m.pattern==8 or m.surface_fx!=0','if m.pattern==8 and m.surface_fx!=0'),
 ('if private: q.target=q.target|0x80000000','if private: q.target=q.target|0x40000000'),
 ('if release: q.op=q.op|4','if release: q.op=q.op|2'),
 ('if not removal and held!=0','if removal and held!=0'),
 ('if incoming==2: return 3','if incoming==1: return 3'),
 ('if pass==0 and not value and same','if pass==0 and value and same'),
 ('if sky and not found: op=op|8','if sky and found: op=op|8'),
 ('if late: op=op|16','if late: op=op|8'),
]
mutations += [
 ('state[0]=1\n\tvar n: u32=0\n\tfor i in 1..<29','state[0]=0\n\tvar n: u32=0\n\tfor i in 1..<29'),
 ('i==4: take=g3_solids_has(mask:, bit: 10)','i==4: take=false'),
 ('i==13: take=g3_solids_has(mask:, bit: 2) and state[6]!=0x3f800000','i==13: take=false'),
 ('i==23: take=state[2]==0','i==23: take=state[2]!=0'),
 ('i==25: take=state[8]!=0','i==25: take=state[8]==0'),
 ('ops[n+j]=32+j','ops[n+j]=33+j'),
 ('ops[n]=29','ops[n]=28'),
 ('chosen[1]=(mask>>1)&1','chosen[1]=(mask>>2)&1'),
 ('chosen[2]=(mask>>3)&1','chosen[2]=(mask>>4)&1'),
 ('as_u32((flags>>11)&1)<<1','as_u32((flags>>11)&1)<<2'),
 ('completed: 28, remaining: 3','completed: 24, remaining: 3'),
 ('detail: state[4]+first','detail: state[4]'),
 ('completed: as_u64(state[5])*28','completed: as_u64(state[5])*24'),
 ('indices[forward+p+1]=indices[p+2]','indices[forward+p+1]=indices[p+1]'),
 ('indices[forward+p+2]=indices[p+1]','indices[forward+p+2]=indices[p+2]'),
 ('if i==2 or i==5: x=0x40400000','if i==2 and i==5: x=0x40400000'),
 ('if (mask&24)==24:','if (mask&24)!=24:'),
 ('if i>=3 and phase==1: break','if i>3 and phase==1: break'),
 ('first and (not second or a>=b)','first and (not second or a>b)'),
 ('if i<=3: take=((flags>>16)&1)==0','if i<3: take=((flags>>16)&1)==0'),
 ('if i==4: take=casts and (mask&1)==0','if i==4: take=casts or (mask&1)==0'),
 ('if i==8: take=(mask&68)==68','if i==8: take=(mask&68)!=68'),
 ('if i==15: take=((flags>>8)&1)==0','if i==15: take=((flags>>8)&1)!=0'),
 ('if ((flags>>43)&1)!=0: part=65534','if ((flags>>43)&1)!=0: part=65533'),
 ('if light!=0: op=op|2','if light==0: op=op|2'),
 ('let bits=(second&0xdfffffff)|(model&0x20000000)','let bits=second'),
 ('if colour and not linear: return q','if colour and linear: return q'),
 ('if cascade or ((mask&1)!=0 and atlas)','if cascade and ((mask&1)!=0 and atlas)'),
 ('if colour and sky: q.op=q.op|4','if not colour and sky: q.op=q.op|4'),
 ('if prefix>=0x20000000:','if prefix>0x20000000:'),
 ('if (sort>>56)<32: op=1','if (sort>>56)<=32: op=1'),
 ('(sort>>56)==127: op=op|8','(sort>>56)!=127: op=op|8'),
 ('bounds[j]=p-2.0','bounds[j]=p-1.0'),
 ('bounds[j+2]=p+2.0','bounds[j+2]=p+1.0'),
 ('detail: binding, completed: as_u64(layer)','detail: layer, completed: as_u64(binding)'),
 ('if mode==1: count=2','if mode==2: count=2'),
 ('row.read_u32_le(0)!=row.len-4','row.read_u32_le(0)==row.len-4'),
 ('dst[4+used+i]=row[i]','dst[4+used+i]=0'),
]
mutations += [
 ('c[12]= -0.83250','c[12]= -0.83251'),
 ('c[10]=13.19774','c[10]=13.19775'),
 ('value=value+c[i*4+j]*rp*tp','value=value+c[i*4+j]*tp'),
 ('if x<0.045: return 0.045','if x<0.045: return 0.04'),
 ('if n<0.0001: n=0.0001','if n<0.0001: n=0.01'),
 ('let t=n/(n+r*r)','let t=n/(n+r)'),
 ('dst[0]=f64_to_bits(e-b)','dst[0]=f64_to_bits(e+b)'),
 ('let f0=0.04+(base-0.04)*metal','let f0=0.04+(base-0.04)*base'),
 ('let dd=nh*nh*(a2-1.0)+1.0','let dd=nh*(a2-1.0)+1.0'),
 ('if nv<0.0001: nv=0.0001','if nv<0.0001: nv=0.001'),
 ('g3_solids_transmit(nv)*base/pi','g3_solids_transmit(nl)*base/pi'),
 ('distribution*visible*fresnel*nl','distribution*visible*fresnel*nv'),
]
mutations += [
 ('if i<=4: return 65531+i','if i<4: return 65531+i'),
 ('if i==5: return G3_MODEL_PARTS','if i==6: return G3_MODEL_PARTS'),
 ('bank.len<2 or op>2','bank.len<2 or op>=2'),
 ('if op==2: step=1','if op==2: step=2'),
 ('if debug and next<bank[i]','if debug or next<bank[i]'),
]
mutations += [
 ('state[3]*26, completed:','state[3]*25, completed:'),
 ('let start=(state[5]-v.len/7)*28','let start=(state[5]-v.len/7)*24'),
 ('indices[first+i]=ix[i]','indices[first+i]=0'),
 ('bank[p+2]=m.base_b','bank[p+2]=m.base_g'),
 ('m.pattern_scale=bank[p+23]','m.pattern_scale=bank[p+22]'),
 ('ix.len>0xffffffff-first','ix.len>=0xffffffff-first'),
 ('n>0x7fffffff-vertex','n>=0x7fffffff-vertex'),
 ('if key.len<21 or fits.len<1 or fits[0]>(fits.len-1)/71:', 'if false:'),
 ('j==0 or j>=19','false'),
 ('state[3]>0xffffffff/26','state[3]>=0xffffffff/26'),
 ('state[5]>0xffffffff/28','state[5]>=0xffffffff/28'),
 ('v.len/7>state[5]','v.len/7>=state[5]'),
 ('ix.len>state[4]','ix.len>=state[4]'),
 ('shape>=0x1000000 or at.len<6','shape>0x1000000 or at.len<6'),
 ('cls>31 or shape>=0x1000000','cls>31 and shape>=0x1000000'),
 ('at.len<6 or held.len<4: return q','at.len<6 and held.len<4: return q'),
 ('before.len<3 or now.len<3: return GD_NONE','before.len<3 or now.len<3: return 0'),
 ('i==5: take=g3_solids_has(mask:, bit: 11)','false: take=g3_solids_has(mask:, bit: 11)'),
 ('i==10: take=g3_solids_has(mask:, bit: 4)','i!=10: take=g3_solids_has(mask:, bit: 4)'),
 ('i==12 or i==14: take=', 'true: take='),
 ('i==13: take=g3_solids_has','false: take=g3_solids_has'),
 ('i==17: take=g3_solids_has','false: take=g3_solids_has'),
 ('i==21: take=(flags&1)!=0','true: take=(flags&1)!=0'),
 ('chosen.len<3: return GD_NONE','chosen.len<3: return 0'),
 ('corners.len<24: return false','corners.len<24: return true'),
 ('if i==3: bit=6','if false: bit=6'),
 ('if i==4: bit=0','if i!=4: bit=0'),
 ('if g3_solids_has(mask:, bit:):','if true:'),
 ('if e<0.0: e=0.0','if false: e=0.0'),
 ('if b<0.0: b=0.0','if false: b=0.0'),
 ('if nh<0.0: nh=0.0','if false: nh=0.0'),
 ('if dot>0.0: k=k-dot','if true: k=k-dot'),
 ('if row.len<9 or dst.len<2: return false','if row.len<9 or dst.len<2: return true'),
 ('if dst.len<2: return false\n\tlet r=g3_solids_rough','if dst.len<2: return true\n\tlet r=g3_solids_rough'),
]
