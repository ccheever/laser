from pathlib import Path
import os, subprocess, sys
g = Path(sys.argv[1])
src = ''.join((g/f).read_text() for f in (g/'join').read_text().splitlines())
cases = [
    ('validation','id:): return i','id:): return declared.len','validation'),
    ('split','p[right+2]=17','p[right+2]=16','index'),
    ('copy','result.copies=copies','result.copies=0','index'),
    ('remove','p[a+2]=p[a+2]-1','p[a+2]=p[a+2]','index'),
    ('range','if mode==4 and found','if mode>=3 and found','index'),
    ('reserve','if need>gc_pages_room(p)','if need>=gc_pages_room(p)','retry'),
    ('release','p[2]=p[2]+1','p[2]=p[2]+2','index'),
]
vectors = Path('vectors.lsrk').read_text()
replay = (g/'oracle/replay.lsrk').read_text()
for name, old, new, test in cases:
    assert old in src,old
    body = src.replace(old,new)
    select = ['pub fn test_gc_pages_'+s for s in vectors.split('pub fn test_gc_pages_')[1:] if s.startswith(test)]
    if test!='validation': body+=replay
    file = Path(name+'.lsrk')
    file.write_text(body+''.join(select))
    result = subprocess.run([os.environ['LASER'],'test',file],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    Path(name+'.log').write_text(result.stdout)
    assert result.returncode and 'FAIL test_gc_pages_'+test in result.stdout, (name,result.stdout[-2000:])
    print('refused',name,flush=True)
