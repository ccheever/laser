"""Generate three-arm replay functions in scratch. Always preserve full records."""
import os,sys,struct,subprocess,collections
from pathlib import Path
s=Path(os.environ['S'])
def vectors():
    with open(s/'vectors.bin','rb') as f:
        while header:=f.read(12):
            op,status,code=struct.unpack('<III',header)
            fields=[f.read(int.from_bytes(f.read(4),'little')) for _ in range(5)]
            yield op,status,code,*fields
def literal(data):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in data)+'"'
def run(data,batch):
    source=s/f'replay_{batch}.lsrk'
    with open(source,'w') as f:
        f.write((s/'location.lsrk').read_text().replace('pub fn test_loc_', 'fn loc_historical_'))
        for i,(op,status,code,raw,key,cfg,want,fix) in data:
            n=len(raw)+len(cfg)+len(want)+len(fix)+len(key)
            words=max(160,64+6*n) if op<=10 else max(640,512+8*n)
            if words>1048576:raise ValueError(f'vector {i} requires large workspace ({words} words)')
            f.write(f'\npub fn test_loc_vector_{i}() -> u32:\n  facets no_gc, fuel\n')
            f.write(f'  var mem: FixedArray[u32, {words}]=fixed_new()\n')
            f.write(f'  return loc_compare(edit a: mem.as_mut_slice(), op: {op}, status: {status}, code: {code}, raw: {literal(raw)}, key: {literal(key)}, config: {literal(cfg)}, want: {literal(want)}, fix: {literal(fix)})\n')
    subprocess.run([os.environ['LASER'],'test',source,'--target=native64'],check=True)
def main():
    mode=sys.argv[1] if len(sys.argv)>1 else 'sample'
    sample=collections.defaultdict(list)
    data=[]
    total=0
    for i,v in enumerate(vectors()):
        op,status,code,raw,key,cfg,want,fix=v
        if mode=='sample':
            if op in (25,26,40,41,42,63,90,91,92):continue
            if len(raw)>200:continue
            bucket=(op,code) if op in (6,7,11,12,13,16,23) else (op,0)
            if len(sample[bucket])>=1:continue
            sample[bucket].append(i)
        elif mode!='all' and op not in map(int,mode.split(',')):continue
        data.append((i,v))
        if len(data)==128:
            run(data,total)
            total+=len(data)
            data=[]
    if data:run(data,total)
    print('three-arm vectors',total+len(data),mode)
if __name__=='__main__':main()
