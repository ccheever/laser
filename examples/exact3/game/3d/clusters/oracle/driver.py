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
    return code

mutations=[
    ('d2==zero or d2>=r2','d2==zero and d2>=r2'),
    ('let floor2: f32=0.0001','let floor2: f32=0.0002'),
    ('one-ratio*ratio','one-ratio'),
    ('weight*incident*cone','weight*cone'),
    ('cosine>=inner','cosine>inner'),
    ('if inner<=outer','if inner<outer'),
    ('if spot: cone','if not spot: cone'),
    ('three-two*t','three-t'),
    ('lamp.blue)*intensity','lamp.green)*intensity'),
    ('dst.len<3','dst.len<=3'),
]
