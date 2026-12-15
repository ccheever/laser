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
    (work/'original.rs').write_text(body)
    for name in ('fit.rs','reference.rs'):shutil.copy(base/name,work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'reference.rs','-o','sun_stock')
    raw=run('./sun_stock',binary=True)
    fits=(work/'fits.bin').read_bytes()
    f=base/'fits.hex'
    if update:f.write_text(''.join(fits[i:i+312].hex()+'\n' for i in range(0,len(fits),312)))
    assert fits==bytes.fromhex(f.read_text())
    path=base/'rooms.hex'
    if update: path.write_text(raw.hex()+'\n')
    assert raw==bytes.fromhex(path.read_text())

def cases(info,literal):
    raw=bytes.fromhex((base/'rooms.hex').read_text())
    assert len(raw)==208
    info['vectors']={'room':(len(raw)-16)//12}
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
    return code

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
])
