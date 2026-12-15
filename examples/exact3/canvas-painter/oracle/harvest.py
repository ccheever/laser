import os,shutil,subprocess,gzip,hashlib,io,struct
from pathlib import Path

def observe(src,stock):
    p=src/'translate.rs'
    t=p.read_text()
    def hook(name,body):
        nonlocal t
        pos=t.index("pub fn "+name+"(")
        start=t.index("{",pos)+1
        t=t[:start]+body+t[start:]
    hook('new','cp_trace::init(size);')
    hook('add_image','''
        cp_trace::add(source,&image);
        let result=self.observed_add(source,image);
        cp_trace::added(&result);
        result
    }
    fn observed_add(&mut self,source:&str,image:Image)->Result<(),CanvasError>{''')
    hook('translate','''
        let before=RETAINED;
        let result=self.observed_translation(lists);
        cp_trace::trace(lists,before,&result);
        result
    }
    fn observed_translation(&mut self,lists:&[&[u8]])->Result<PaintList,CanvasError>{'''.replace('RETAINED','self.retained' if stock else '{#[cfg(test)] {self.retained} #[cfg(not(test))] {self.h[4] as usize}}'))
    p.write_text(t+'\n'+Path('oracle/trace.rs').read_text())
def read(data):
    file=io.BytesIO(data)
    while header:=file.readline():
        row=header.decode().strip()
        if row.startswith('C '):
            lists=[file.read(struct.unpack('<I',file.read(4))[0]) for _ in range(int(row.split()[2]))]
            yield row,lists,file.readline().decode().strip()
        else: yield row,[],''

def harvest(s,r,run,e):
    logs=[]
    for name in ['reference','integrated']:
        location=s/name
        os.environ["CARGO_TARGET_DIR"]=str(s/("trace-target-"+name))
        if not location.exists():
            shutil.copytree(r,location,ignore=shutil.ignore_patterns('.git','target'))
        src=location/'canvas-painter/src'
        if name=='reference':
            shutil.copyfile(r/'canvas-painter/src/translate.rs',src/'translate.rs')
        log=s/(name+'.trace')
        log.unlink(missing_ok=True)
        os.environ['CP_TRACE']=str(log)
        observe(src,name=='reference')
        run('cargo','test','--offline','--locked','-p','exact-canvas-painter','--','--test-threads=1',cwd=location)
        logs.append(log.read_bytes())
    del os.environ['CP_TRACE']
    run('python3','oracle/adapter/overlay.py')
    stock,ported=logs
    if stock!=ported:
        mismatches=[]
        for i,(a,b) in enumerate(zip(read(stock),read(ported),strict=True)):
            if a!=b: mismatches.append((i,str(a)[:90],a[2],b[2]))
        raise AssertionError((len(mismatches),mismatches[:8]))
    rows=list(read(stock))
    e['trace']=dict(callbacks=sum(a.startswith('C ') for a,b,c in rows),
        refused=sum(c.startswith('E ') for a,b,c in rows),
        images=sum(a.startswith('I ') for a,b,c in rows),
        sha256=hashlib.sha256(stock).hexdigest())
    print(e['trace'])
    Path('oracle/callbacks.gz').write_bytes(gzip.compress(stock,mtime=0))
    return rows
