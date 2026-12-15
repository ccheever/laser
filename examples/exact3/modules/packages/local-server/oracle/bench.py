import resource

def bench():
    path=tree/'modules/packages/local-server/src/callback.rs'
    rust=re.search(r'^pub fn host_is_loopback.*?^}',path.read_text(),re.M|re.S).group()
    body=(root/'oracle/bench.rs').read_text()
    for side,pre,flags in [('rust',rust,[]),('native','include!("abi/local.rs");',['--cfg','native','-L','.','-lstatic=local'])]:
        (work/'bench.rs').write_text(pre+'\n'+body)
        run('rustc','--edition=2021','-O','bench.rs','-o',side,*flags)
    def sample(side):
        read,write=os.pipe()
        pid=os.fork()
        if pid==0:
            os.close(read)
            os.dup2(write,1)
            os.execv(str(work/side),[side])
        os.close(write)
        _,status,usage=os.wait4(pid,0)
        assert not status
        ns,ok=map(int,os.read(read,1024).split())
        os.close(read)
        assert ok==500000
        return dict(ns=ns,rss_kib=usage.ru_maxrss/(1024 if sys.platform=='darwin' else 1),accepted=ok)
    samples=[]
    for i in range(8):
        order=['rust','native'] if i%2==0 else ['native','rust']
        pair={side:sample(side) for side in order}
        print(pair,flush=True)
        samples.append(pair)
    (root/'baseline.json').write_text(json.dumps(dict(workload='Host header',calls=800000,samples=samples),indent=2)+'\n')
