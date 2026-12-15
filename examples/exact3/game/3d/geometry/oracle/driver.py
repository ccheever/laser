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
    closed=t.split('let closed = ',1)[1].split(';\n    for (name, shape)',1)[0]
    record=(base/'shapes.rs').read_text().split('fn main()',1)[0].split('fn digest',1)[1]
    (work/'record.rs').write_text('fn digest'+record)
    (work/'arch_ref.rs').write_text('fn closed() -> [(&\'static str,Shape);6]{'+closed+'}\nfn digest'+record)
    shutil.copy(base/'arch.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'arch.rs','-o','arch')
    run('./arch')
    shutil.copy(base/'organic.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'organic.rs','-o','organic')
    run('./organic')
    shutil.copy(base/'ribbon.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'ribbon.rs','-o','ribbon')
    run('./ribbon')
    for name in ['vertex','shapes','heights','height_errors','arch','organic','ribbon']:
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
    code+='\n'+(base/'height.lsrk').read_text()+'\n'
    arch=bytes.fromhex((base/'arch.hex').read_text())
    assert len(arch)==18*128
    info['vectors']['architecture']=18
    code+=literal('G3_ARCH',arch)+(base/'arch.lsrk').read_text()+'\n'
    for i in range(6):
        code+='\n@export_abi\npub fn test_g3_arch_'+str(i)+'() -> bool:\n\tfacets fuel\n'
        code+='\treturn g3_test_arch('+str(i)+')\n'
    data=bytes.fromhex((base/'organic.hex').read_text())
    assert len(data)==17*64
    info['vectors']['organic']=17
    code+=literal('G3_ORGANIC',data)+(base/'organic.lsrk').read_text()+'\n'
    for i in range(17):
        code+='\n@export_abi\npub fn test_g3_organic_'+str(i)+'() -> bool:\n\tfacets fuel\n'
        code+='\treturn g3_test_organic(G3_ORGANIC.tail('+str(i*64)+'))\n'
    data=bytes.fromhex((base/'ribbon.hex').read_text())
    assert len(data)==12*144
    info['vectors']['ribbon']=12
    code+=literal('G3_RIBBON',data)+(base/'ribbon.lsrk').read_text()+'\n'
    return code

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
 ('let pi=f32_from_bits(0x40490fdb)','let pi=f32_from_bits(0x40490fda)'),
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

mutations += [
 ('gm_v3_dot(a: face, b: n)<0.0', 'gm_v3_dot(a: face, b: n)>0.0'),
 ('second=c', 'second=b'),
 ('a: base, b: k, c: j, edit ix:', 'a: base, b: j, c: k, edit ix:'),
 ('if w>=x or w>=y or w>=z', 'if w>=x or w>y or w>=z'),
 ('if kind==2 and not g3_values_nonnegative(w)', 'if kind==2 and g3_values_nonnegative(w)'),
 ('if n<4 or n>128', 'if n<4 or n>=128'),
 ('if rise<0.0: return g3_shape_fail(5)', 'if rise<=0.0: return g3_shape_fail(5)'),
 ('if rise>0.0001: faces=faces+8', 'if rise>0.0: faces=faces+8'),
 ('if bit==0: return -1.0', 'if bit==1: return -1.0'),
 ('if i==1: return half.y', 'if i==1: return half.z'),
 ('z: half.z-bevel', 'z: half.z+bevel'),
 ('let sa=g3_arch_sign(edge/2)', 'let sa=g3_arch_sign(edge%2)'),
 ('let sy=g3_arch_sign((corner/2)%2)', 'let sy=g3_arch_sign(corner%2)'),
 ('GMV3(x: 0.0, y: hz, z: hy)', 'GMV3(x: 0.0, y: hy, z: hz)'),
 ('let width=f32_from_bits(x)+f32_from_bits(w)', 'let width=f32_from_bits(x)'),
 ('1.0-g3_shape_float(i)/g3_shape_float(n)', '1.0-g3_shape_float(i)/g3_shape_float(n+1)'),
 ('h+t.sine*r', 'h-t.sine*r'),
 ('if pier==1:', 'if pier==0:'),
 ('normal: gm_v3_neg(mid)', 'normal: mid'),
 ('if param<3 or param>128', 'if param<=3 or param>128'),
 ('if f32_from_bits(x)<0.0: return g3_shape_fail(5)', 'if f32_from_bits(x)<=0.0: return g3_shape_fail(5)'),
 ('if indices==0: return g3_shape_fail(6)', 'if indices==0: return g3_shape_fail(5)'),
 ('if area<0.0: plan.detail=1', 'if area>0.0: plan.detail=1'),
 ('(b.z-a.z)*(c.x-a.x)', '(b.x-a.x)*(c.x-a.x)'),
 ('if k==a or k==b or k==c: continue', 'if k==a or k==b: continue'),
 ('if reverse==1: return count-1-i', 'if reverse==1: return i'),
 ('if left==3:', 'if left==2:'),
 ('order[at+j]=order[at+j+1]', 'order[at+j]=order[at+j]'),
 ('x: b.z-a.z, y: 0.0, z: -(b.x-a.x)', 'x: b.z-a.z, y: 0.0, z: b.x-a.x'),
 ('if gm_v3_dot(a: normal, b: normal)<0.5:', 'if gm_v3_dot(a: normal, b: normal)>0.5:'),
 ('g3_shape_float(i%n)/g3_shape_float(n)', 'g3_shape_float(i)/g3_shape_float(n)'),
 ('if p.x<=0.00001: return mesh', 'if p.x>=0.0: return mesh'),
 ('let ny= -(b.x-a.x)/length', 'let ny=(b.x-a.x)/length'),
 ('let nr=(b.z-a.z)/length', 'let nr=(a.z-b.z)/length'),
 ('a: q+2, b: q+1, c: q+3', 'a: q+2, b: q+3, c: q+1'),
 ('let top=g3_arch_tri(mesh:', 'let top=g3_arch_tri(mesh: g3_shape_empty()'),
]

mutations += [
 ('x*%0x27d4eb2d','x*%0x27d4eb2c'),
 ('(h>>13))*%0xc2b2ae35','(h>>13))*%0xc2b2ae34'),
 ('return t*t*(3.0-2.0*t)','return t*t*(2.0-2.0*t)'),
 ('ty=g3_org_smooth(p.y-fy)','ty=g3_org_smooth(p.x-fx)'),
 ('let z=as_u32(f64_to_i32_sat(f32_to_f64(fz)))','let z=as_u32(f64_to_i32_sat(f32_to_f64(fx)))'),
 ('let phi=(1.0+gm_sqrt(5.0))*0.5','let phi=(1.0+gm_sqrt(4.0))*0.5'),
 ('if i>=8: p=GMV3(x: b, y: 0.0, z: a)','if i>=8: p=GMV3(x: a, y: 0.0, z: b)'),
 ('if g3_arch_flip(a: p, b: q, c: r, n: sum):','if not g3_arch_flip(a: p, b: q, c: r, n: sum):'),
 ('if (row>>10)==key: return row&1023','if (row>>10)==key: return row&31'),
 ('let j=g3_shape_tri(at: 12*i, a:, b: ab, c: ca','let j=g3_shape_tri(at: 12*i, a:, b: ca, c: ab'),
 ('let end=g3_shape_tri(at: l, a: ab, b: bc, c: ca','let end=g3_shape_tri(at: l, a: bc, b: ab, c: ca'),
 ('x<=f32_to_bits(10000.0)','x<f32_to_bits(10000.0)'),
 ('n<2 or n>32: return g3_shape_fail(1)','n<=2 or n>32: return g3_shape_fail(1)'),
 ('if n<1 or n>3: return g3_shape_fail(4)','if n<1 or n>=3: return g3_shape_fail(4)'),
 ('if n<3 or n>8: return g3_shape_fail(6)','if n<=3 or n>8: return g3_shape_fail(6)'),
 ('let t=gm_sin_cos(g3_shape_float(i)*2.3999631)','let t=gm_sin_cos(g3_shape_float(i)*2.3)'),
 ('let width=gm_max(a: r*0.24, b: 0.03)','let width=gm_max(a: r*0.24, b: 0.02)'),
 ('if flip: face=gm_v3_neg(dir)','if flip: face=dir'),
 ('p: gm_v3_sub(a: root, b: w), n:, colour: 0xff6e8276','p: gm_v3_sub(a: root, b: w), n:, colour: 0xff6e8277'),
 ('p: gm_v3_add(a: n, b: face)','p: gm_v3_sub(a: n, b: face)'),
 ('if gm_v3_dot(a: n, b: n)>0.000000000001','if gm_v3_dot(a: n, b: n)>0.0'),
 ('seed: seed+%0x517cc1b7','seed: seed+%0x517cc1b6'),
 ('0.72*n1+0.28*n2','0.28*n1+0.72*n2'),
 ('a: 0xff76867a, b: 0xffffffff','a: 0xff76877a, b: 0xffffffff'),
 ('let lobe_seed=seed+%(k*%0x9e3779b9)','let lobe_seed=seed+%k'),
 ('y: h*0.64','y: h*0.62'),
 ('tag: 4, seed:))','tag: 3, seed:))'),
 ('dy*dy*0.20','dy*dy*0.15'),
 ('a: gn, k: 0.65','a: gn, k: 0.55'),
 ('ix[k*240+i]=base+tri[i]', 'ix[k*240+i]=tri[i]'),
]

mutations += [
 ('if points.len<6 or points.len%3!=0','if points.len<=6 or points.len%3!=0'),
 ('if not g3_org_size(width) or not g3_org_size(thickness)', 'if not g3_org_size(width) and not g3_org_size(thickness)'),
 ('if not g3_values_finite(points[i])', 'if g3_values_finite(points[i])'),
 ('or length<0.0001: return g3_rib_error', 'or length<=0.0001: return g3_rib_error'),
 ('g3_rib_error(code: 4, index: i, value: length)', 'g3_rib_error(code: 4, index: i+1, value: length)'),
 ('if not (dot>= -0.999)', 'if not (dot>= -1.0)'),
 ('detail: 37*count, completed: vertices','detail: 38*count, completed: vertices'),
 ('let v=gm_cross(a:, b:)\n\tlet q=gm_cross(a: v, b: w)', 'let v=gm_cross(a: b, b: a)\n\tlet q=gm_cross(a: v, b: w)'),
 ('let k=1.0/(1.0+gm_v3_dot(a:, b:))','let k=1.0/(2.0+gm_v3_dot(a:, b:))'),
 ('>0.99: axis=g3_shape_axis(0)','>1.0: axis=g3_shape_axis(0)'),
 ('let old=g3_shape_load(src: frames, i: base-34)','let old=g3_shape_load(src: frames, i: base-31)'),
 ('let left=gm_v3_sub(a: center, b: right)','let left=gm_v3_add(a: center, b: right)'),
 ('let half=gm_sqrt(gm_max(a: (1.0+dot)*0.5','let half=gm_sqrt(gm_max(a: (1.0+dot)*0.1'),
 ('if gm_v3_dot(a: sum, b: sum)>0.000001','if gm_v3_dot(a: sum, b: sum)<0.000001'),
 ('k: gm_min(a: w/rc, b: 2.0*w)','k: gm_min(a: w, b: 2.0*w)'),
 ('k: gm_min(a: t/uc, b: 2.0*t)','k: gm_min(a: t, b: 2.0*t)'),
 ('frames[i+33]=1', 'frames[i+33]=0'),
 ('if gm_v3_dot(a: n, b: hint)<0.0', 'if gm_v3_dot(a: n, b: hint)>0.0'),
 ('let raw=gm_cross(a: gm_v3_sub(a: c, b: a), b: gm_v3_sub(a: d, b: b))','let raw=gm_cross(a: gm_v3_sub(a: b, b: a), b: gm_v3_sub(a: d, b: b))'),
 ('if gm_v3_dot(a: raw, b: raw)<=0.000000000001', 'if gm_v3_dot(a: raw, b: raw)>=0.000000000001'),
 ('hint: gm_v3_neg(g3_shape_load(src: f, i: 0))','hint: g3_shape_load(src: f, i: 0)'),
 ('a: slt, b: srt, c: ert, d: elt', 'a: slt, b: srt, c: elt, d: ert'),
 ('if left: side=0','if left: side=3'),
 ('if bottom: side=9','if bottom: side=0'),
 ('if g3_rib_abs(lateral)>=g3_rib_abs(vertical)', 'if g3_rib_abs(lateral)<g3_rib_abs(vertical)'),
 ('if mesh.index_count==0: return g3_shape_fail(7)', 'if mesh.index_count!=0: return g3_shape_fail(7)'),
 ('if not g3_values_finite(v[7*i+j])','if g3_values_finite(v[7*i+j])'),
 ('if not (length>=0.998 and length<=1.002)', 'if not (length>=0.998 or length<=1.002)'),
 ('or frames.len<size.detail', 'or frames.len<=size.detail'),
 ('let t=f32_from_bits(thickness)*0.5', 'let t=f32_from_bits(thickness)*0.25'),
]
