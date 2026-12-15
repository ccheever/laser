from pathlib import Path
from harvest import read
import gzip,os,re
s=Path(os.environ['S'])

def bytes_k(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

def series(rows):
    group=[]
    for row,lists,result in rows:
        if row.startswith('N '):
            if group: yield name,w,y,group
            _,w,y,name=row.split()
            group=[]
        else: group.append((row,lists,result))
    if group: yield name,w,y,group

def generate(data,extra):
    cases=[]
    reasons={v:int(k) for k,v in (row.split("\t") for row in Path("oracle/reasons.tsv").read_text().splitlines())}
    seen=set()
    for name,w,y,group in series(read(data)):
        if not extra:
            if '::' not in name or 'dash' in name or 'path_budget' in name: continue
            if any(len(b)!=1 or len(b[0])>1500 or not a.startswith('C ') for a,b,c in group): continue
        single=short=False
        steps=''
        for row,lists,result in group:
            if row.startswith('I '):
                single='"s" 1 1 1 ' in row
                if single:
                    steps+='\tif cp_add_image(edit h: h.as_mut_slice(),source: b"s",width: 1,height: 1,count: 1,handle: 0)!=0: return false\n'
                    continue
                short='"a" 2 1 2 ' in row
                assert extra and (short or '"a" 2 2 4 ' in row)
                if short:
                    steps+='\tif cp_add_image(edit h: h.as_mut_slice(),source: b"a",width: 2,height: 1,count: 2,handle: 0)!=0: return false\n'
                    continue
                steps+='\tif cp_add_image(edit h: h.as_mut_slice(),source: b"a",width: 2,height: 2,count: 4,handle: 0)!=0: return false\n'
                continue
            if row.startswith('A '): continue
            code=count=answer=0
            if result.startswith('E '):
                reason=result.split('"')[1]
                if 'counts' in reason: code=2
                elif ' is truncated' in reason: code=6
                elif ' operands at byte' in reason: code=8
                elif 'Over(' in result: code=62
                else: code=reasons[reason.split(': ')[-1]]
            else:
                _,count,answer=result.split()
            if 'every_record_kind' in name:
                key=(code,lists[0][8])
                if key in seen: break
                seen.add(key)
            steps+=f'\tif not cp_replay(edit h: h.as_mut_slice(),s: {bytes_k(lists[0])},expected: {code},count: {count},answer: {answer},pixels: pixels.as_slice()): return false\n'
        if not steps: continue
        prefix='extra' if extra else 'trace'
        init=''.join(f'\tpixels[{i}]={v}\n' for i,v in enumerate([0xff1e140a,0x32000014,0x7c1e3c5a,0xff000000])) if extra else ''
        if short: init='\tpixels[0]=4278190335\n\tpixels[1]=4294901760\n'
        if single: init='\tpixels[0]=4278650889\n'
        cases.append(f"""
// {name}
pub fn test_cp_{prefix}{len(cases)}() -> bool:
	facets no_gc, fuel
	var h: FixedArray[u64,4096]=fixed_new()
	var pixels: FixedArray[u32,4]=fixed_new()
{init}	if cp_new(edit h: h.as_mut_slice(),w: {w},y: {y},unit_present: false)!=0: return false
{steps}	return true
""")
    return cases
def cases():
    return generate(gzip.decompress(Path('oracle/callbacks.gz').read_bytes()),False)+generate(Path('oracle/scenes.bin').read_bytes(),True)
if __name__=='__main__':
    tests=cases()
    print(len(tests))
    (s/'replay.lsrk').write_text((s/'engine.lsrk').read_text()+Path('oracle/replay.lsrk').read_text()+''.join(tests))

def mutations(engine,tests,test):
    count=0
    for line in Path('oracle/mutations.tsv').read_text().splitlines():
        name,case,old,new=line.split('\t')
        body=next(t for t in tests if 'test_cp_'+case+'()' in t)
        if case.startswith(('sweep','invalid')): body=Path('oracle/limits.lsrk').read_text()+body
        assert old in engine,old
        print('checking',name,flush=True)
        test('mut_'+name,engine.replace(old,new)+Path('oracle/replay.lsrk').read_text()+body,True)
        count+=1
    return count
