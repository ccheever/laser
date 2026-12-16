from check import work,run,shutil,root,json,tree

def generated(limit=1_000_000):
    dest=work/'reference'
    examples=dest/'loop/examples'
    sub=examples/'compiled'
    sub.mkdir(exist_ok=True)
    original=(tree/'loop/src/queue.rs').read_text()
    stock=original[original.index('fn refusal_kind'):original.index('fn git(')]
    data=(root/'oracle/fuzz.rs').read_text().replace('1_000_000','limit')
    data=data.replace('fn main() {','fn main() { let limit=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();')
    data=data.replace('println!("{count}");','println!("{count} {}",payloads(limit));')
    (examples/'queue_fuzz.rs').write_text(data+'\n'+stock+'\n'+(root/'oracle/payload.rs').read_text())
    shutil.copy(work/'build/abi/queue.rs',sub)
    log=run(['cargo','rustc','--locked','--offline','-p','exact-loop','--release','--example','queue_fuzz','--message-format=json','--','-L',work/'build','-lstatic=queue'],dest)
    binary,=[x['executable'] for x in map(json.loads,log.splitlines()) if x.get('executable') and x.get('target',{}).get('name')=='queue_fuzz']
    git,payload=map(int,run([binary,str(limit)],dest).split())
    assert git==payload==limit
    return git,payload
