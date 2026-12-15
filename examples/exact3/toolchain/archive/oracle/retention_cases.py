"""Observe unmodified pack.py on complete, shared and damaged origins."""
import hashlib,importlib.util,json,sys,tempfile
from pathlib import Path

def vectors(tree):
    path=tree/'toolchain/pack.py'
    spec=importlib.util.spec_from_file_location('pack',path)
    pack=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(pack)
    seen={}
    def emit(*row):
        seen[json.dumps(row,ensure_ascii=True,separators=(',',':'))]=None
    for value in [False,True,'1',1.0,None,0,-1,-(1<<63),1,2,3,4,5,1<<32,(1<<63)-1]:
        for count in [0,1,2,3,5]:
            with tempfile.TemporaryDirectory() as tmp:
                origin=Path(tmp)
                commits=origin/'commits'
                commits.mkdir()
                def blob(name):
                    data=name.encode()
                    h=hashlib.sha256(data).hexdigest()
                    (origin/(h+'.tar.gz')).write_bytes(data)
                    return h
                shared=blob('shared-runtime')
                for i,letter in enumerate('abcde'[:count],1):
                    c=letter*40
                    row=dict(commit=c,hash=blob('core-'+letter),packed_sequence=i,target='x86_64-unknown-linux-gnu',
                             parts={'javascript':{'hash':shared}})
                    (commits/(c+'.json')).write_text(json.dumps(row))
                extra=['.tar.gz','x.tar.gz','x'*63+'.tar.gz','a'*65+'.tar.gz','a'*64+'.tar.gz','é.tar.gz']
                for name in extra:(origin/name).write_bytes(b'unreferenced')
                before=sorted(p.name for p in origin.glob('*.tar.gz'))
                rows=pack.records(origin)
                try:pack.retain(origin,value)
                except SystemExit as e:
                    assert str(e)=='toolchain.retention-invalid: keep a positive number of packed commits'
                    assert before==sorted(p.name for p in origin.glob('*.tar.gz'))
                    assert len(list(commits.iterdir()))==count
                    emit('retain',type(value) is int,value if type(value) is int else 0,count,-1)
                    continue
                n=len(list(commits.iterdir()))
                emit('retain',True,value,count,n)
                assert [p.exists() for p,_ in rows]==[i<n for i in range(count)]
                hashes=''.join(r['hash']+''.join(p['hash'] for p in r['parts'].values()) for _,r in rows[:n])
                for name in before:
                    emit('live',hashes,name,int((origin/name).exists()))
    return (''.join(line+'\n' for line in seen)).encode()
