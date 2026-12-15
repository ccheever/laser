import re
from pathlib import Path

def prepare(tree, work):
    src=tree/'apple/inputs'
    entries=(src/'entries.rs').read_text()
    engine=(tree/'engine/api/src/lib.rs').read_text()
    tests=(src/'tests.rs').read_text().split('fn the_leeway_is_a_tenth')[1].split('\n}')[0]
    args=re.findall(r'arm\((d\([\d_., ]+\)|None), ([\d_.]+)\)', tests)
    assert len(args)==tests.count('arm(')>0
    (work/'fixture.rs').write_text('['+','.join(f'({d},{now})' for d,now in args)+']')
    deadline=re.search(r'pub struct Deadline \{.*?\n\}', engine, re.S)[0]
    arm=re.search(r'pub fn arm\(.*?\n\}', entries, re.S)[0]
    (work/'reference.rs').write_text('#[derive(Clone, Copy)]\n'+deadline+'\n'+arm+'\n')
    (work/'arm.rs').write_text(Path('oracle/arm.rs').read_text())

def expected(field,bits):
    # Sign and payload of a NaN are target-dependent.
    if int(bits)&0x7fffffffffffffff>0x7ff0000000000000:
        return f'({field}&0x7fffffffffffffff)>0x7ff0000000000000'
    return f'{field}=={bits}'

def replay():
    cases=Path('oracle/arm.tsv').read_text().splitlines()
    output=[]
    for i,line in enumerate(cases):
        p,a,t,n,ok,x,y=line.split()
        output.append(f'''pub fn test_ai_deadline_{i}() -> bool:
	var timing: FixedArray[u64, 2]=fixed_new()
	timing[0]=17
	timing[1]=23
	let present=ai_arm(present: {p}, at: f64_from_bits({a}), tolerance: f64_from_bits({t}), now: f64_from_bits({n}), edit timing: timing.as_mut_slice())
	return present=={ok} and {expected('timing[0]',x)} and {expected('timing[1]',y)}
''')
    return ''.join(output)+'''pub fn test_ai_short_loan() -> bool:
	var timing: FixedArray[u64, 1]=fixed_new()
	timing[0]=27
	let present=ai_arm(present: true, at: 1.0, tolerance: 2.0, now: 3.0, edit timing: timing.as_mut_slice())
	return not present and timing[0]==27
'''
