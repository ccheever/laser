from replay import b,lines
from pathlib import Path

def tests():
    for i,(tag,data,result) in enumerate(lines('more')):
        text=bytearray()
        sets=[]
        for j,s in enumerate(data):
            if s is None: w=2**64-1
            elif type(s)==int: w=s&0xffffffff
            else:
                w=(len(text)<<32)|len(s.encode())
                text.extend(s.encode())
            sets.append(f'\twords[{j}]={w}\n')
        n=len(result.encode())
        header=f'''pub fn test_lo_defects_more_{i}() -> bool:
	var words:FixedArray[u64,{len(data)}]=fixed_new()
{''.join(sets)}	var dst:FixedArray[u8,{n}]=fixed_new()
'''
        if tag=='error':
            action=f'''	var options:FixedArray[u32,3]=fixed_new()
	let n=lo_defects_options(args:words.as_slice(),text:{b(text)},edit options:options.as_mut_slice(),edit dst:dst.as_mut_slice())'''
        else:
            action=f'''	let n=lo_defects_record(fields:words.as_slice(),text:{b(text)},edit dst:dst.as_mut_slice())'''
        yield header+action+f'''
	return n=={n} and dst.as_slice().eq_at(0,{b(result)})
'''
    for file in ['jobs','extra']:
        path=Path(f'oracle/{file}.lsrk')
        if path.exists():
            for test in path.read_text().split('pub fn test_')[1:]:
                yield 'pub fn test_'+test
