"""Compare producer commands with the pinned crate and private bodies."""
from pathlib import Path
import shutil
base=Path('producer/oracle').resolve()
vectors={'shaders':(48,0)}
def harvest(run,work,src,flags,update):
    raw=(src/'faults.rs').read_text()
    rows=raw.split('for (fault, from, to) in [',1)[1].split('] {',1)[0]
    (work/'diagnostics.rs').write_text(raw+'\nfn entries()->Vec<(SolidsFault,&\'static str,&\'static str)>{vec!['+rows+']}\n')
    shutil.copy(base/'observe.rs',work)
    run('rustc','--edition=2021','-O','-C','debug-assertions=yes','-C','overflow-checks=yes',*flags,'observe.rs','-o','observe')
    run('./observe')
    for name,(n,size) in vectors.items():
        data=(work/(name+'.bin')).read_bytes()
        if size:assert len(data)==n*size,(name,len(data))
        p=base/(name+'.hex')
        if update:p.write_text(''.join(data[i:i+64].hex()+'\n' for i in range(0,len(data),64)))
        assert data==bytes.fromhex(p.read_text()),'producer drift in '+name

def cases(info,literal):
    info['vectors']={}
    code=''
    for name,(n,size) in vectors.items():
        data=bytes.fromhex((base/(name+'.hex')).read_text())
        if size:assert len(data)==n*size
        code+=literal('G3_PRODUCER_'+name.upper(),data)
        info['vectors'][name]=n
    return code+'\n'+(base/'replay.lsrk').read_text()

mutations=[]
mutations += [
 ('if tag>=48: return flags','if tag>48: return flags'),
 ('flags|(as_u64(1)<<tag)','flags&(as_u64(1)<<tag)'),
 ('development and tag<48','development or tag<48'),
 ('if gd_find(src:, pat: before)==GD_NONE','if gd_find(src:, pat: before)!=GD_NONE'),
 ('if host: n=gd_replace','if not host: n=gd_replace'),
 ('if n==GD_NONE: return G3Progress(status: 1, detail: 0, completed: 0, remaining: 0)','if n==GD_NONE: return G3Progress(status: 9, detail: 0, completed: 0, remaining: 0)'),
 ('n==GD_NONE or n>dst.len: return G3Progress(status: 2, detail: tag','n==GD_NONE or n>dst.len: return G3Progress(status: 1, detail: tag'),
]
for i in range(27):
    key=f'if i=={i}: return g3_solids_replace'
    mutations.append((key,key.replace(f'=={i}:','==99:')))
