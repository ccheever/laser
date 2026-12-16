"""Generate the two listener implementations with identical host completions."""
import shutil


def parts(src,oracle):
    def adapter(name):
        return (oracle/'adapter'/(name+'.rs')).read_text()+'\n'
    fields=src[src.index('pub struct BuildOutcome'):src.index('impl DevServer {')]
    old=src[src.index('impl DevServer {'):src.index('fn pid_alive(')]
    new=adapter('bind')+adapter('rebuild')
    adopted=fields.replace('    generation: u64,\n    retained: Vec<PathBuf>,','    publication: [u64;8],')
    guard=src[src.index('struct ConnectionGuard'):src.index('fn try_acquire_slot(')]
    serve=src[src.index('fn try_acquire_slot('):src.index('fn allowed_host(')]
    return (fields+old,guard+serve),(adopted+new,guard+adapter('listener'))


def install(oracle,path):
    src=path.read_text()
    (_, (bind,listener))=parts(src,oracle)
    prefix=src[:src.index('pub struct BuildOutcome')]
    probe=src[src.index('fn pid_alive('):src.index('fn read_routes(')]
    def adapter(name):
        return (oracle/'adapter'/(name+'.rs')).read_text()+'\n'
    routes=adapter('route')
    serve=''.join(adapter(s) for s in ('http','serve','assets','response'))
    path.write_text(prefix+bind+probe+routes+listener+serve)


def stage(root,w,oracle):
    src=(root/'cli/src/ops/dev/server.rs').read_text()
    state=src[src.index('#[derive(Clone, Debug)]'):src.index('pub struct BuildOutcome')]
    for name,(bind,listener) in zip(['old','ad'],parts(src,oracle)):
        (w/(name+'_live.rs')).write_text(state+bind+listener)
    for name in ('live_cases.rs','run_live.rs'):shutil.copy(oracle/name,w)


def compare(run,w,oracle):
    stage(run.tree,w,oracle)
    run.link(w/'live_cases.rs','live_cases','-L','.','-lstatic=manual')
    return int(run.run(w/'live_cases'))


def replay(oracle):
    from replay import lit
    tests=(oracle/'live_tests.lsrk').read_text()
    def add(name,expr):
        nonlocal tests
        tests+=f'pub fn test_xcli_live_{name}() -> bool:\n\treturn {expr}\n'
    for i,(option,miss,fault,result) in enumerate([(0,0,0,9),(0,99,0,9),(0,100,0,11),(1,0,0,9),(65536,1,0,10)]+[(1,0,j,j+10 if j<=4 else 15 if j==7 else 9) for j in range(2,9)]):
        add('bind'+str(i),f'xdl_bind(value: {option},tries: {miss},fault: {fault},want: {result},port: 5321)')
    for i,plan in enumerate([[0],[1],[0,1,2,3,4,5,1,0,1],[5,5,5,5,0,1]]):
        trace=[]
        retained=[]
        for gen,v in enumerate(plan,1):
            trace.extend([1,2 if v%2 else 3]+[4]*(v//2))
            retire=0
            if v%2:
                trace.append(5)
                retained.insert(0,gen)
                if len(retained)>2:
                    retire=retained.pop()
                    trace.append(7)
            else:trace.extend([6,8])
            trace.extend([10]+(retained+[0,0])[:2]+[retire])
        add('publish'+str(i),f'xdl_publish(plan: {lit(bytes(plan))},trace: {lit(bytes(trace))})')
    for i,s in enumerate(['42-77','run-r','r-42','gen-42','http://127.0.0.1:42/','Too many concurrent connections','.exact/dev-web','127.0.0.1','.exact/dev-ios','cannot bind 127.0.0.1:42','no free loopback port in 8765..=8864','read bound port','configure listener','create shutdown pair','create r'],1):
        add('text'+str(i),f'xdl_text(task: {i},x: 42,y: 77,s: b"r",want: {lit(s+(": offline" if i>=10 else ""))})')
    for i,(s,answer) in enumerate([('run-0-1',1),('run-+42-7',43),('run-3',4),('run--',0),('run-4294967296',0),('run-4294967295-',4294967296),('run-002-1',3),('other',0),('run-x',0),('run-4-now',0),('run-4',0),('run-+',0),('run-',0),('run-1a',0),(b'run-2-\xff',0)]):
        add('pid'+str(i),f'xcli_stale(name: {lit(s)},current: 4)=={answer}')
    for i,(op,status,stop,n) in enumerate([(0,0,0,1),(1,1,0,1),(1,2,0,8),(1,0,1,8),(1,0,0,2),(2,0,0,3),(2,1,0,7),(3,1,0,4),(4,0,0,6),(4,1,0,5),(5,0,0,1),(6,0,0,1),(7,0,0,1),(8,0,0,0)]):
        add('listen'+str(i),f'xcli_listen(op: {op},status: {status},stop: {str(bool(stop)).lower()})=={n}')
    add('slot','xcli_slot(n: 0)==1 and xcli_slot(n: 31)==32 and xcli_slot(n: 32)==0 and xcli_slot(n: 33)==0')
    add('prune','not xcli_prune(unix: true,alive: true) and xcli_prune(unix: true,alive: false) and xcli_prune(unix: false,alive: true)')
    add('timeout','xcli_timeout(op: 7)==20 and xcli_timeout(op: 5)==250 and xcli_timeout(op: 1)==2000')
    add('stop','xcli_shutdown(op: 0,live: true)==1 and xcli_shutdown(op: 0,live: false)==0 and xcli_shutdown(op: 1,live: false)==2 and xcli_shutdown(op: 2,live: false)==0')
    add('source','xcli_summary_source(passed: false,count: 0)==2 and xcli_summary_source(passed: false,count: 1)==3 and xcli_summary_source(passed: true,count: 2)==1')
    tests+=r'''pub fn test_xcli_live_separator() -> bool:
    var d: FixedArray[u8,3]=fixed_new()
    if xcli_summary(index: 0,count: 2,part: b"a",edit d: d.as_mut_slice())!=1: return false
    if xcli_summary(index: 1,count: 2,part: b"b",edit d: d.as_mut_slice())!=3: return false
    return d.as_slice().eq_at(0,b"\n\nb")
'''.replace('    ','\t')
    return tests


def mutations(run,batch,body,tests):
    seeds=[
        ('start','st[1]=8765','st[1]=8766','bind0'),
        ('last','st[1]>=8864','st[1]>=8863','bind1'),
        ('exhausted','next=11','next=10','bind2'),
        ('ephemeral','st[1]=value-1','st[1]=value','bind3'),
        ('explicit','if st[3]!=0: next=10','if st[3]!=0: next=11','bind4'),
        ('setting','next=op+10','next=op+9','bind6'),
        ('directory','if op==7: next=15','if op==7: next=14','bind10'),
        ('creation name','s: b"run-"','s: b"job-"','text2'),
        ('url','b"http://127.0.0.1:"','b"http://127.0.0.2:"','text5'),
        ('overload','b"Too many concurrent connections"','b"Busy"','text6'),
        ('detail','s: b": "','s: b":_"','text10'),
        ('pid','pid>4294967295','pid>=4294967295','pid5'),
        ('own','pid==as_u64(current)','pid!=as_u64(current)','pid9'),
        ('plus','if name[4]==43','if name[4]==45','pid1'),
        ('remove','return not unix or not alive','return not unix and not alive','prune'),
        ('bound','if n>=32','if n>32','slot'),
        ('interrupt','if status==1: return 1','if status==1: return 8','listen1'),
        ('wake','status!=0 or stop','status!=0 and stop','listen3'),
        ('capacity','if status!=0: return 5','if status!=0: return 6','listen9'),
        ('sleep','if op==7: return 20','if op==7: return 21','timeout'),
        ('shutdown','if op==0 and live','if op==0 or live','stop'),
        ('generation','state[1]+=1','state[1]+=2','publish0'),
        ('advance','state[6]+=1','state[6]+=2','publish2'),
        ('drop','state[4]=state[3]','state[4]=state[2]','publish3'),
        ('preserve','state[3]=state[2]','state[3]=state[1]','publish2'),
        ('unpublished','else: next=3','else: next=2','publish0'),
        ('message','if count==0: return 2','if count==0: return 3','source'),
        ('separator','b"\\n\\n"','b"\\n"','separator')]
    return batch.refuse(run,body,tests,['listener','publish'],[(a,b,c,'live_'+d) for a,b,c,d in seeds],6,'dev')
