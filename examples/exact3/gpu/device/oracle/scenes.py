import os,subprocess,hashlib,struct,json
from pathlib import Path
from shard import s,test
def rows():
    raw=(s/'rows').read_bytes()
    i=0
    while i<len(raw):
        j=i+5+raw[i+4]
        end=j+1+raw[j]
        yield int.from_bytes(raw[i:i+4],'little'),raw[i+4:end]
        i=end
if __name__=='__main__':
    data=list(rows())
    dictionary=(s/'dictionary').read_bytes()
    header=(s/'scene').read_bytes()+struct.pack('<I',len(dictionary))+dictionary
    sources='types lifecycle schema wire'.split()+Path('validation.order').read_text().split()
    body='\n'.join(Path(x+'.lsrk').read_text() for x in sources)+Path('oracle/scene.lsrk').read_text()
    part=int(os.getenv("PART",0))
    parts=int(os.getenv("PARTS",1))
    total=0
    size=int(os.getenv("SIZE",100))
    groups=int(os.getenv('GROUPS_PER_BATCH',4))
    directory=s/'scenes'
    directory.mkdir(exist_ok=True)
    file=directory/f'scene{part}.lsrk'
    for pos in range(part*groups*size,len(data),size*groups*parts):
        src=body
        batch=data[pos:pos+groups*size]
        for j in range(0,len(batch),size):
            packet=header+b''.join(x for _,x in batch[j:j+size])
            src+=test(pos+j,packet).replace('gd_replay','gd_scenes').replace('edit buf:', 'edit reason:').replace('16384]=fixed_new','3584]=fixed_new').replace('4096]=fixed_new','256]=fixed_new')
        key=hashlib.sha256((Path(os.environ['KPORT']+'/compiler-pin').read_text()+src).encode()).hexdigest()
        log=directory/(key+'.log')
        if not log.exists():
            file.write_text(src)
            result=subprocess.run([os.environ['LASER'],'test',file,'--target=native64'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            print(pos,result.stdout[:500],flush=True)
            assert result.returncode==0 and 'passed' in result.stdout
            log.write_text(result.stdout)
        total+=len(batch)
        (s/f'scenes{part}.json').write_text(json.dumps(dict(passed=total)))
        if 'PROBE' in os.environ:break
