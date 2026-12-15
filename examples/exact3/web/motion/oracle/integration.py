from pathlib import Path
import re
def run_tests(run,cargo,rust,work,env,harvest):
    libs=[]
    import json
    for row in map(json.loads,cargo('build','--message-format=json').splitlines()):
        for name in row.get('filenames',[]):
            if name.endswith('.rlib'):
                libs.extend(['-L',str(Path(name).parent)])
                if row['target']['name'] in ['exact_motion','exact_web_motion'] and (harvest or row['target']['name']=='exact_motion'):
                    libs.extend(['--extern',row['target']['name']+'='+name])
    path=rust/'web/motion/src'
    target=work/('trace' if harvest else 'adapter')
    if harvest:
        # Keep every reference body intact. Expose read access for private test queries.
        (work/'probe.rs').write_text((path/'lib.rs').read_text()+'\nimpl Motion { pub fn probe(&self)->&Engine {&self.engine} }\n')
        (work/'codec.rs').write_bytes((path/'codec.rs').read_bytes())
        run('rustc','--edition=2021','--crate-type=rlib',work/'probe.rs',*libs,'-o',work/'libprobe.rlib')
        libs.extend(['--extern','probe='+str(work/'libprobe.rlib'),'--cfg','harvest'])
    else:
        libs.extend(['-L',work,'-lstatic=wm'])
    run('rustc','--test','--edition=2021','oracle/adapter/lib.rs',*libs,'-o',target,
        env=dict(env,BINDINGS=str(work/'webmotion.rs'),TESTS=str(path/'tests.rs')))
    log=run(target,'--test-threads=1','--nocapture')
    (work/(target.name+'.log')).write_text(log)
    print(log[-260:])
    assert '14 passed; 0 failed; 0 ignored' in log
    return [r for s,r in sorted(re.findall('TRACE ([0-9]+) (.*)',log),key=lambda x:int(x[0]))]

def trace(rows):
    import struct
    v=bytearray()
    for line in rows:
        meta,words=line.split('|')
        n,m,t=meta.split(' ')
        data=bytes.fromhex(t)
        v.extend(struct.pack('<III',int(n),int(m),len(data)))
        v.extend(data)
        values=[int(s,16) for s in words.split()]
        assert len(values)==int(n)+int(m)
        v.extend(struct.pack('<'+'Q'*len(values),*values))
    return 'const WM_TRACE: Slice[u8]=b"'+''.join(chr(92)+'x%02x'%x for x in v)+'"\n'+Path('oracle/replay.lsrk').read_text()

def abi_test(rows):
    import struct,json
    data=bytearray()
    for line in rows:
        t,words,ret,reply=json.loads(line)
        text=bytes.fromhex(t)
        data.extend(struct.pack('<IIQ',len(text),len(words)-17,int(ret,16)%(1<<64)))
        for x in words: data.extend(struct.pack('<Q',int(x,16)))
        data.extend(text)
        for x in reply: data.extend(struct.pack('<Q',int(x,16)))
    return 'const WM_ABI: Slice[u8]=b"'+''.join(chr(92)+'x%02x'%x for x in data)+'"\n'+Path('oracle/abi.lsrk').read_text()
