from pathlib import Path
import shutil
base=Path('geometry/oracle').resolve()

def harvest(run,work,src,flags,update):
    text=(src.parent/'tests/shapes.rs').read_text()
    p=text.index('fn primitives()')
    (work/'primitives.rs').write_text(text[p:text.index('\n}',p)+2])
    shutil.copy(base/'shapes.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'shapes.rs','-o','shapes')
    run('./shapes')
    t=(src.parent/'tests/arch_heightfield.rs').read_text()
    functions=''
    for name in ('starter','tiny'):
        body=t.split(f'let {name}_fn = |x: f32, z: f32| ',1)[1].split(';\n    let '+('actual' if name=='starter' else 'tiny_actual'),1)[0]
        functions+='fn '+name+'(x:f32,z:f32)->f32{'+body+'}\n'
    (work/'height_functions.rs').write_text(functions)
    shutil.copy(base/'height.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'height.rs','-o','height')
    run('./height')
    for name in ['vertex','shapes','heights','height_errors']:
        data=(work/(name+'.bin')).read_bytes()
        path=base/(name+'.hex')
        if update: path.write_text(''.join(data[i:i+64].hex()+'\n' for i in range(0,len(data),64)))
        assert data==bytes.fromhex(path.read_text()),'shape drift in '+name

def cases(info,literal):
    code=''
    info['vectors']={}
    for name,count,stride in [('vertex',1,32),('shapes',56,64)]:
        data=bytes.fromhex((base/(name+'.hex')).read_text())
        assert len(data)==count*stride
        code+=literal('G3_REF_'+name.upper(),data)
        info['vectors'][name]=count
    code+=(base/'shapes.lsrk').read_text()
    for i in range(8):
        code+='\n@export_abi\npub fn test_g3_primitive_'+str(i)+'() -> bool:\n\tfacets fuel\n'
        code+='\treturn g3_test_shape('+str(i)+')\n'
    code+=literal('G3_HEIGHTS',bytes.fromhex((base/'heights.hex').read_text()))
    code+=literal('G3_HEIGHT_ERRORS',bytes.fromhex((base/'height_errors.hex').read_text()))
    info['vectors'].update(heightfields=6,height_samples=1519,height_errors=12)
    return code+'\n'+(base/'height.lsrk').read_text()+'\n'

mutations=[]
mutations += [
 ('if i<2: return 0x0304','if i<1: return 0x0304'),
 ('rgba: 0xffffffff)','rgba: 0xffffff00)'),
 ('value.rgba=rgba','value.rgba=0'),
 ('x!=0 and x<0x7f800000','x!=0 and x<=0x7f800000'),
 ('if not g3_shape_positive(values[i])','if g3_shape_positive(values[i])'),
 ('v[at+5]=f32_to_bits(n.z)','v[at+5]=f32_to_bits(n.y)'),
 ('ix[at+2]=c','ix[at+2]=b'),
 ('a:, b: c, c: d, edit ix:', 'a:, b: d, c: c, edit ix:'),
 ('x0=gm_min(a: x0, b: p.x)','x0=gm_min(a: x0, b: p.z)'),
 ('z1=gm_max(a: z1, b: p.z)','z1=gm_max(a: z1, b: p.y)'),
 ('if v.len%7!=0','if v.len%7==0'),
 ('dst[4*i+j]=as_u8(word>>(j*8))','dst[4*i+j]=as_u8(word>>(j*7))'),
 ('size.completed<=as_u64(v/7)','size.completed<as_u64(v/7)'),
 ('size.remaining<=as_u64(ix)','size.remaining<as_u64(ix)'),
 ('if kind>7: return g3_shape_fail','if kind>=7: return g3_shape_fail'),
 ('kind==6 and x>=y','kind==6 and x>y'),
 ('or m<3 or m>256','or m<=3 or m>256'),
 ('if n<3 or n>256: return g3_shape_fail','if n<3 or n>=256: return g3_shape_fail'),
 ('indices: (bands-1)*6*n','indices: (bands-1)*5*n'),
 ('vertices: 4*n+6','vertices: 4*n+5'),
 ('indices: 12*q*n','indices: 11*q*n'),
 ('vertices: 4*n+2','vertices: 4*n+1'),
 ('vertices: 2*n+2','vertices: 2*n+1'),
 ('indices: 6*n*m','indices: 5*n*m'),
 ('if j==1 or j==2: s=1.0','if j==1 or j==3: s=1.0'),
 ('let a=(i+1)%3','let a=(i+2)%3'),
 ('face: 2*i+1, center: gm_v3_scale(a: normal, k: -extent)','face: 2*i+1, center: gm_v3_scale(a: normal, k: extent)'),
 ('w=gm_v3_scale(a: g3_shape_axis(0), k: f32_from_bits(x))','w=gm_v3_scale(a: g3_shape_axis(2), k: f32_from_bits(x))'),
 ('0x40490fdb','0x40490fda'),
 ('if q==2: return GMTurn','if q==3: return GMTurn'),
 ('a: base, b: s+1, c: s','a: base, b: s, c: s+1'),
 ('if r>bands/2:', 'if r>=bands/2:'),
 ('if r==1: lift=-h','if r==1: lift=h'),
 ('turn.sine*a.sine','turn.sine*a.cosine'),
 ('let ny=r/slant','let ny=height/slant'),
 ('a: apex, b: apex+2, c: apex+1','a: apex, b: apex+1, c: apex+2'),
 ('if j==1: r=f32_from_bits(outer)','if j==0: r=f32_from_bits(outer)'),
 ('let r=big+small*w.cosine','let r=big+small*w.sine'),
 ('c: a+row+1, d: a+row','c: a+row, d: a+row+1'),
]

mutations += [
 ('return 1048576', 'return 1048575'),
 ('f32_from_bits(x1)<=x', 'f32_from_bits(x1)<x'),
 ('not g3_values_nonnegative(floor_span)', 'not g3_values_finite(floor_span)'),
 ('if vx>limit/vz: return g3_hf_error(3)', 'if vx>limit/vz: return g3_hf_error(2)'),
 ('requested: count)', 'requested: count+1)'),
 ('if count>as_u64(g3_shape_height_limit())','if count>=as_u64(g3_shape_height_limit())'),
 ('if not g3_shape_positive(dx) or not g3_shape_positive(dz)','if not g3_shape_positive(dx) and not g3_shape_positive(dz)'),
 ('if state.len<10: return g3_hf_error(6)','if state.len<=10: return g3_hf_error(6)'),
 ('cols==0 or cols>256','cols==0 or cols>=256'),
 ('rows==0 or rows>256','rows==0 or rows>=256'),
 ('let x=f32_from_bits(size_x)*0.5','let x=f32_from_bits(size_x)*0.25'),
 ('and s[9]<=s[7]','and s[9]<s[7]'),
 ('f32_from_bits(origin)+g3_shape_float(i)', 'f32_from_bits(origin)-g3_shape_float(i)'),
 ('if i==s[7]: return G3Request','if i!=s[7]: return G3Request'),
 ('index!=s[9] or index>=s[7]', 'index==s[9] or index>=s[7]'),
 ('if not g3_values_finite(bits): return 7','if g3_values_finite(bits): return 7'),
 ('h[index]=bits','h[index]=0'),
 ('if i+1==count: return i','if i+1==count: return 0'),
 ('if i==0: return 0\n\treturn i-1','if i==0: return 1\n\treturn i-1'),
 ('h.len<s[7] or v.len/7<s[7]', 'h.len<=s[7] or v.len/7<s[7]'),
 ('let dx=gm_max(a: g3_shape_float(i1-i0)*f32_from_bits(s[2]), b: floor_span)', 'let dx=gm_max(a: g3_shape_float(i1-i0)*f32_from_bits(s[2]), b: 0.0)'),
 ('GMV3(x: -sx, y: 1.0, z: -sz)','GMV3(x: sx, y: 1.0, z: -sz)'),
 ('a: a+1, b: a+nx, c: a+nx+1','a: a+1, b: a+nx+1, c: a+nx'),
]
