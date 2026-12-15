from pathlib import Path
import shutil

base=Path('clusters/oracle').resolve()

def harvest(run,work,src,flags,update):
    tests=(src/'lamps/tests.rs').read_text()
    calls=tests[tests.index('fn point_sample_includes_range_incidence_and_distance_floor'):].replace('#[test]','')
    (work/'calls.rs').write_text(calls)
    shutil.copy(base/'reference.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'reference.rs','-o','lighting')
    run('./lighting')
    rows=(work/'lux.bin').read_bytes()
    path=base/'lux.hex'
    if update: path.write_text(''.join(rows[i:i+80].hex()+'\n' for i in range(0,len(rows),80)))
    assert rows==bytes.fromhex(path.read_text()),'stock illuminance drift'

    grid=(src/'clusters.rs').read_text()
    (work/'original_grid.rs').write_text(grid[grid.index('pub(crate) const CELLS'):grid.index('fn cells(')])
    shutil.copy(base/'project.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'project.rs','-o','project')
    run('./project')
    rows=(work/'projection.bin').read_bytes()
    path=base/'projection.hex'
    if update: path.write_text(''.join(rows[i:i+408].hex()+'\n' for i in range(0,len(rows),408)))
    assert rows==bytes.fromhex(path.read_text()),'stock projection drift'

def cases(info,literal):
    data=bytes.fromhex((base/'lux.hex').read_text())
    count,extra=divmod(len(data),80)
    assert count and not extra
    info['vectors']={'illuminance':count}
    code=(base/'tests.lsrk').read_text()
    for i in range(0,count,20):
        chunk=data[i*80:(i+20)*80]
        name='G3_LUX_'+str(i)
        code+='\n'+literal(name,chunk)+f'''@export_abi
pub fn test_g3_lux_{i}() -> bool:
	facets fuel
	for i in 0..<{len(chunk)//80}:
		if not g3_test_lux({name}.tail(i*80)): return false
	return true
'''
    code+='\n'+(base/'projection.lsrk').read_text()
    rows=bytes.fromhex((base/'projection.hex').read_text())
    n,extra=divmod(len(rows),408)
    assert n and not extra
    info['vectors']['projection']=n
    for i in range(0,n,8):
        chunk=rows[408*i:408*(i+8)]
        name='G3_PROJECTION_'+str(i)
        code+='\n'+literal(name,chunk)+f"""@export_abi
pub fn test_g3_projection_{i}() -> bool:
	facets fuel
	for i in 0..<{len(chunk)//408}:
		if not g3_test_projection({name}.tail(i*408)): return false
	return true
"""
    return code

mutations=[
    ('d2==zero or d2>=r2','d2==zero and d2>=r2'),
    ('let floor2: f32=0.0001\n\tvar denom','let floor2: f32=0.0002\n\tvar denom'),
    ('let window=one-ratio*ratio','let window=one-ratio'),
    ('weight*incident*cone','weight*cone'),
    ('cosine>=inner','cosine>inner'),
    ('if inner<=outer','if inner<outer'),
    ('if spot: cone','if not spot: cone'),
    ('three-two*t','three-t'),
    ('lamp.blue)*intensity','lamp.green)*intensity'),
    ('dst.len<3','dst.len<=3'),
]


mutations.extend([
    ('dst[11]=outer','dst[11]=inner'),
    ('near*two>far','near*two<far'),
    ('near+(far-near)*j/steps','near+(far-near)*j'),
    ('dst[12+i]=splits[i]','dst[12+i]=0'),
    ('if d+r<near:','if d+r<=near:'),
    ('d-r<=near: return result','d-r<near: return result'),
    ('if high<zero or low>n:','if high<=zero or low>=n:'),
    ('if axis==1:', 'if axis==0:'),
    ('if p[0]==1 and z==23:', 'if p[0]==1 and z==22:'),
    ('if outer>=zero and d2>zero:', 'if outer>=zero and d2<zero:'),
    ('peak*f32_from_bits(light[7])','peak*f32_from_bits(light[6])'),
])
