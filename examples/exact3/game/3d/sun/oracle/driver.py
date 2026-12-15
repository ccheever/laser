from pathlib import Path
import shutil

base=Path('sun/oracle').resolve()
def harvest(run,work,src,flags,update):
    original=(src/'cascade.rs').read_text()
    quality=(src.parent/'tests/shadow_quality.rs').read_text()
    case=quality[quality.index('    let high_max ='):quality.index('    let ok = check_cascade_room_invariant')]
    sweep=quality[quality.index('    for k in 10..60 {'):quality.index('        assert!(\n            check_cascade_room_invariant')]
    body=original[original.index('pub(crate) fn fit('):]+'\nfn original_sweep(out:&mut Vec<u8>){\n'+case
    body+='fit_row(out,&cam,1.0,toward,&high_max,7,None);\n'+sweep
    body+='for room in [None,Some(9.0)] {fit_row(out,&c,1.0,toward,&sh,7,room);} }}'
    for f in ['shadow.wgsl','shadow_high.wgsl']:shutil.copy(src/f,work)
    body+=f'\n#[path="{src}/text.rs"] mod text;\n'
    body+=original[original.index('fn text_common('):original.index('/// Each cascade')].split('/// Each cascade')[0]
    fault=(src/'shadow_quality.rs').read_text()
    body+=fault[fault.index('pub(crate) fn apply_high_shadow_fault'):fault.index('/// Deterministic CPU')]
    body+='\nfn classify(slack:f32)->Result<f32,f32> {\n'
    body+=fault[fault.index('    let mut worst_slack'):fault.index('    let m = &matrices[0]')]
    body+=fault[fault.index('    worst_slack = worst_slack.min(slack);'):]
    decl=original[original.index('pub(crate) const BIAS:'):original.index('type Declare')]
    decl+=original[original.index('fn declare_rigid('):original.index('impl<M: crate::producer::models::Moving>')]
    (work/'declarations.rs').write_text(decl)
    (work/'original.rs').write_text(body)
    for name in ('fit.rs','reference.rs','shaders.rs'):shutil.copy(base/name,work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'reference.rs','-o','sun_stock')
    raw=run('./sun_stock',binary=True)
    for name in ['strings','plans']:
        b=(work/(name+'.bin')).read_bytes()
        f=base/(name+'.hex')
        if update:f.write_text(''.join(b[i:i+320].hex()+'\n' for i in range(0,len(b),320)))
        assert b==bytes.fromhex(f.read_text())
    fits=(work/'fits.bin').read_bytes()
    f=base/'fits.hex'
    if update:f.write_text(''.join(fits[i:i+312].hex()+'\n' for i in range(0,len(fits),312)))
    assert fits==bytes.fromhex(f.read_text())
    path=base/'rooms.hex'
    if update: path.write_text(raw.hex()+'\n')
    assert raw==bytes.fromhex(path.read_text())

def cases(info,literal):
    raw=bytes.fromhex((base/'rooms.hex').read_text())
    assert len(raw)==208+7*12
    info['vectors']={'room':16,'thresholds':(len(raw)-208)//12}
    code=literal('G3_SUN_CASES',raw)+(base/'tests.lsrk').read_text()
    fits=bytes.fromhex((base/'fits.hex').read_text())
    count=len(fits)//312
    assert len(fits)==312*count and count>0
    info['vectors']['fits']=count
    for start in range(0,count,12):
        data=fits[start*312:(start+12)*312]
        table='G3_SUN_FITS_'+str(start)
        code+='\n'+literal(table,data)+f'''@export_abi
pub fn test_g3_sun_fit_{start}() -> bool:
	facets fuel
	let data={table}
	for i in 0..<{len(data)//312}:
		if not g3_test_sun_fit(data.tail(i*312)): return false
	return true
'''
    return shaders(literal,info)+code

mutations=[('let gap: f32=3.25','let gap: f32=3.0'),('if shadows.quality==0','if shadows.quality==1')]

mutations.extend([
    ('let log_weight: f32=0.7','let log_weight: f32=0.6'),
    ('if (i&2)!=0: sx=1.0','if (i&1)!=0: sx=1.0'),
    ('if gm_abs(toward.y)<threshold','if gm_abs(toward.y)>threshold'),
    ('and far<=f32_from_bits(cam[2])','and far<f32_from_bits(cam[2])'),
    ('if (flags&4)!=0: pad','if (flags&4)==0: pad'),
    ('if (flags&1)!=0: return gm_round','if (flags&1)==0: return gm_round'),
    ('let high=z+radius+reach','let high=z+radius-reach'),
    ('let lean: f32=1.25','let lean: f32=1.5'),
    ('if slack<tolerance','if slack>tolerance'),
    ('if i>=shadows.cascades: break','if i>shadows.cascades: break'),
])

def shaders(literal,info):
    import struct
    b=bytes.fromhex((base/'strings.hex').read_text())
    t=[]
    while b:
        n=struct.unpack_from('<I',b)[0]
        t.append(b[4:4+n])
        b=b[4+n:]
    assert len(t)==21
    trace=bytes.fromhex((base/'plans.hex').read_text())
    assert len(trace)==12*140
    info['vectors'].update(shaders=len(t)-1,plans=len(trace)//140)
    code=literal('G3_SUN_PLANS',trace)+literal('G3_SUN_ANCHORS',t[16])
    for i,data in enumerate(t):
        if i==16:continue
        name='G3_SUN_TEXT_'+str(i)
        code+=literal(name,data)
        if i<12:
            c=i//3
            if i%3==0: cmd=f'g3_shadow_receiver_wgsl(n: {c}, baked: false, '
            else: cmd=f'g3_sun_text(n: {c}, high: {str(i%3==2).lower()}, '
        elif i<15:cmd=f'g3_sun_pass(index: {i-12}, '
        elif i==15:cmd='g3_sun_core(baked: false, '
        else:cmd=f'g3_sun_fault(src: G3_SUN_ANCHORS, tag: {i-17}, '
        n=len(data)
        code+=f'''@export_abi
pub fn test_g3_sun_text_{i}() -> bool:
	facets fuel
	let expected={name}
	var dst: FixedArray[u8, {n+1}]=fixed_new()
	dst[{n}]=88
	if {cmd}edit dst: dst.as_mut_slice().take_mut(0))!={n}: return false
	if {cmd}edit dst: dst.as_mut_slice().take_mut({n}))!={n}: return false
	for j in 0..<{n}:
		if dst[j]!=expected[j]: return false
	return dst[{n}]==88
'''
    return code

mutations.extend([
    ('if n>=2: at=', 'if n>2: at='),
    ('if n>3: return 0xffffffff\n\tif baked', 'if n>=3: return 0xffffffff\n\tif baked'),
    ('if not high: return g3_sun_append','if high: return g3_sun_append'),
    ('if not found: return 0xffffffffffffffff','if found: return 0xffffffffffffffff'),
    ('let angle = 0.0;', 'let angle = 1.0;'),
    ('dst[at+2]=k/2','dst[at+2]=k/3'),
    ('if not local:', 'if local:'),
    ('if unbiased: dst','if not unbiased: dst'),
    ('if index>=3: return 0','if index>3: return 0'),
])

def cameras(run,work,flags):
    """Compare shifted real-valued lenses against the private Rust fit."""
    shutil.copy(base/'cameras.rs',work)
    run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','g3_native',
        'abi/g3.rs','-Lnative=.','-lstatic=g3','-o','libg3_native.rlib')
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,
        '--extern','k=libg3_native.rlib','cameras.rs','-o','cameras')
    rows,refused=map(int,run('./cameras').split())
    assert rows>=1_000_000 and 0<refused<rows
    return dict(seed='286ab3e178de0321',rows=rows,refused=refused)
