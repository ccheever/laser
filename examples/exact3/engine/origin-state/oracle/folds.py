from pathlib import Path
import os,shutil,struct,subprocess
from join import state,S
R=Path(os.environ['R'])
O=Path('oracle')
ref=S/'ref'
def prepare():
    for f in ['Cargo.lock','Cargo.toml','harvest.rs']: shutil.copy(O/f,ref)
    shutil.copytree(R/'engine/origin-state/src',ref/'observe',dirs_exist_ok=True)
    file=ref/'observe/fold.rs'
    code=file.read_text().replace('pub fn apply(self,','fn observed_apply(self,')
    file.write_text(code+'\n'+(O/'observe.rs').read_text())
    file=ref/'observe/capture.rs'
    code=file.read_text().replace('pub(super) fn stamp_rows(', 'fn observed_stamp_rows(')
    file.write_text(code+'\n'+(O/'observe_stamp.rs').read_text())
    os.environ['OS_STAMPS']=str(S/'stamps')
    (S/'stamps').write_text('')
    manifest=ref/'Cargo.toml'
    manifest.write_text(manifest.read_text().replace('../rust/engine/origin-state/src/lib.rs','observe/lib.rs'))
    os.environ['OS_TRACE']=str(S/'trace')
    (S/'trace').write_text('')
def encode(lines):
    dictionary={}
    def atom(s):
        if s.startswith('x'):return dictionary.setdefault(s,len(dictionary)+1)
        return int(s)
    def row(s):
        r=list(map(atom,s.split(',')))
        return [len(r),*r]
    def rows(r):
        return [len(r),*(x for s in r for x in row(s))]
    def step(s):
        op=int(s[0])
        return [op,*row(s[2:])]
    last=None
    groups=[]
    calls=0
    for line in lines:
        start,ops,result,counts=line.split(' | ')
        limit,mode,before=start.split(' ',2)
        if last!=start:
            cutoff,known,*base=before.split()
            cut=[] if cutoff=='-' else [cutoff]
            groups.append(([int(limit),int(mode),int(known),*rows(base),*rows(cut)],[]))
        last=f'{limit} {mode} {result}'
        _,known,*after=result.split()
        steps=ops.split()
        groups[-1][1].append(([len(steps),*(i for s in steps for i in step(s)),*map(int,counts.split()),int(known)],after))
        calls+=1
    data=bytearray()
    def write(words):
        for w in words: data.extend(struct.pack('<H',w))
    write([len(dictionary)])
    for s in dictionary:
        v=bytes.fromhex(s[1:])
        write([len(v)])
        data.extend(v)
    write([len(groups)])
    for hdr,batches in groups:
        write(hdr+[len(batches)])
        for batch,after in batches: write(batch+[len(after)])
        write(rows(after))
    return data,calls,len(groups)
def literal(data):
    return 'b"'+''.join('\\x%02x'%c for c in data)+'"'

def batches():
    lines=(S/'trace').read_text().splitlines()
    result=[]
    cursor=0
    while cursor<len(lines):
        size=48
        if lines[cursor].split()[1]!='0':
            size=500
            for i,line in enumerate(lines[cursor:cursor+size]):
                if line.split()[1]=='0':
                    size=i
                    break
        data,c,g=encode(lines[cursor:cursor+size])
        result.append(data)
        cursor+=size
    return result
def tests(data):
    return (O/'replay.lsrk').read_text()+''.join(f'\npub fn test_os_folds_{i}() -> u32:\n\treturn os_replay('+literal(d)+')\n' for i,d in enumerate(data))
if __name__=='__main__':
    data=batches()
    print([len(d) for d in data])
    (S/'replay.lsrk').write_text(state()+tests(data))
