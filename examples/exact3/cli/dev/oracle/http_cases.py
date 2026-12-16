import shutil


def stage(root,w,oracle):
    src=(root/'cli/src/ops/dev/server.rs').read_text()
    constants=src[src.index('const MAX_HEADER_LINE'):src.index('const MAX_STATIC_FILE_BYTES')]
    (w/'orig_http.rs').write_text(constants+src[src.index('fn allowed_host('):src.index('fn handle_connection(')])
    shutil.copy(oracle/'adapter/http.rs',w/'ad_http.rs')
    shutil.copy(oracle/'http_cases.rs',w)


def compare(run,w,oracle):
    stage(run.tree,w,oracle)
    run.link(w/'http_cases.rs','http_cases','-L','.','-lstatic=manual')
    assert run.run(w/'http_cases')==(oracle/'http.jsonl').read_text()
    return 316


def replay(oracle):
    import json
    from replay import lit
    tests=(oracle/'http_tests.lsrk').read_text()
    for i,(s,port,width,fault,(answer,consumed,reads,clock)) in enumerate(map(json.loads,(oracle/'http.jsonl').read_text().splitlines())):
        if 'Ok' in answer:
            a,b=answer['Ok']
            code=0
        else:
            code,a=answer['Err']
            b=''
        tests+=f'pub fn test_xcli_read_{i}() -> bool:\n\treturn xdh_test(s: {lit(s)},port: {port},width: {width},fault: {fault},consumed: {consumed},reads: {reads},clock: {clock},code: {code},a: {lit(a)},b: {lit(b)})\n'
    return tests

def mutations(run,batch,body,tests):
    seeds=[
        ('expired','if kind!=0: next=4','if kind!=0: next=6',5),
        ('timeout','code=408','code=407',2),
        ('interrupted','if kind==1: return 1','if kind==1: return 6',1),
        ('empty','if s.len==0: return 5','if s.len==0: return 6',6),
        ('utf8','!=as_u64(n): return 8','!=as_u64(n): return 7',8),
        ('carriage','!=end: return 10','!=end: return 11',9),
        ('method','m==0: return 12','m==0: return 13',11),
        ('space','v!=s.len: return 15','v!=s.len: return 13',16),
        ('missing','(flags&1)==0: return 23','(flags&1)==0: return 24',17),
        ('standard','return port==80','return port==81',18),
        ('ipv6','b"[::1]"','b"[::2]"',22),
        ('duplicate host','(flags&1)!=0: return 20','(flags&1)!=0: return 21',34),
        ('duplicate origin','(flags&2)!=0: return 21','(flags&2)!=0: return 22',36),
        ('duplicate site','(flags&4)!=0: return 22','(flags&4)!=0: return 23',38),
        ('site','(flags&32)==0','(flags&32)!=0',40),
        ('origin','b"http://"','b"https:/"',0),
        ('count','st[3]>=64','st[3]>64',71)]
    return batch.refuse(run,body,tests,['http'],[(a,b,c,'read_'+str(d)) for a,b,c,d in seeds],4,'dev')
