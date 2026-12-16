import shutil


def stage(root,w,oracle):
    src=(root/'cli/src/ops/dev.rs').read_text()
    old=src[src.index('pub fn run('):src.index('fn resolve_simulator_noninteractive(')]
    old+=src[src.index('fn report_build('):src.index('#[cfg(test)]\nmod dev_tests')]
    (w/'old_cmd.rs').write_text(old)
    ad=(oracle/'adapter/command.rs').read_text()
    (w/'ad_cmd.rs').write_text(ad[:ad.index('fn open_browser(')]+ad[ad.index('fn report_build('):])
    shutil.copy(oracle/'command_cases.rs',w)


def compare(run,w,oracle):
    stage(run.tree,w,oracle)
    run.link(w/'command_cases.rs','command_cases','-L','.','-lstatic=manual')
    result=int(run.run(w/'command_cases'))
    assert result==1010
    return result


def replay(oracle):
    from replay import lit
    import json,itertools
    tests=(oracle/'command_tests.lsrk').read_text()
    def flag(f):return str(bool(f)).lower()
    def add(name,expr):
        nonlocal tests
        tests+=f'pub fn test_xcli_dev_{name}() -> bool:\n\treturn {expr}\n'
    for i,text in enumerate(json.loads((oracle/'lines.json').read_text()),1):
        add('line'+str(i),f'xdc_line(tag: {i},want: {lit(text)})')
    for i,(net,has,sim,active) in enumerate(itertools.product([False,True],repeat=4)):
        want=json.dumps(dict(url='u' if net else None,host='ios' if has else None,rebuilds=42,
                     simulator={'udid':'id','name':'"','runtime':'\n'} if sim else None,interactive=active),separators=(',',':'))
        add('json'+str(i),f'xdc_result(net: {flag(net)},has: {flag(has)},sim: {flag(sim)},active: {flag(active)},want: {lit(want)})')
    for kind,host in enumerate(['','web','ios','macos']):
        for i in range(33):
            once,pick,no,as_json,tty,app=(bool(i&1),bool(i&2),bool(i&4),bool(i&8),bool(i&16),i!=32)
            tag=16
            if not app:tag=10
            elif pick and (host in ('web','macos') or no or as_json or once or not tty):
                tag={'web':11,'macos':12}.get(host,13)
            elif once:tag=15 if host=='macos' else 14
            add(f'gate{kind}_{i}',f'xdc_check(host: {lit(host)},once: {flag(once)},pick: {flag(pick)},no_tty: {flag(no)},json: {flag(as_json)},app: {flag(app)},tty: {flag(tty)},tag: {tag},kind: {kind})')
    for i,(kind,fail,count,ops) in enumerate([(3,0,0,[1,8]),(3,1,0,[1,6]),(1,0,0,[2,3,8]),(2,2,2,[2,3,4,4,6]),(0,2,0,[2,3,6]),(2,5,0,[2,3,5,7]),(2,0,0,[2,3,5,8])]):
        add('once'+str(i),f'xdc_once(kind: {kind},op: {15 if kind==3 else 14},failed: {fail},count: {count},steps: {lit(bytes(ops))})')
    start=[18,19,20,21,22]
    mac=[17,18,21,22,25,26,27]
    ready=[26,27]
    end=[43,44,45,46,91]
    for i,(kind,bad,ms,tty,keys,ops) in enumerate([
            (1,0,0,1,'q',start+[23]+ready+end),(2,24,0,1,'',start+[24,45,46,92]),
            (3,25,0,1,'',mac[:5]+[45,92]),(0,19,0,1,'',[18,19,92]),
            (3,0,299,1,'wq',mac+[30,31,33,39,27]+end),
            (3,30,0,1,'wq',mac+[30,32,39,27,43,44,45,91]),
            (2,0,0,1,'rq',start+[24]+ready+[40,41,27]+end),
            (0,21,299,1,'',start+[28,39,28]),
            (0,0,300,0,'',[18,19,20,22,28,39,40,41,28]),
            (0,27,0,1,'x',start+ready+end),
            (3,0,0,1,'\x03',mac+[43,44,45,91]),
            (1,0,300,1,'\x00q',start+[23]+ready+[39,40,41,27]+end),
            (0,0,0,1,'xq',start+ready+[39,27]+end),
            (2,24,0,0,'',[18,19,20,22,24,46,92]),
            (3,25,0,0,'',[17,18,22,25,92])]+
            [(0,0,0,1,key+'q',start+ready+[n,39,27]+end) for key,n in zip('wmiIl?',range(33,39))]):
        add('loop'+str(i),f'xdc_seq(kind: {kind},failed_at: {bad},elapsed: {ms},tty: {flag(tty)},keys: {lit(keys)},steps: {lit(bytes(ops))})')
    for i,(web,ios,macos) in enumerate(itertools.product([False,True],repeat=3)):
        steps=[0,1]+[j for j,v in enumerate([web,ios,macos],2) if v]+[0]
        add('reload'+str(i),' and '.join(f'xcli_dev_rebuild(op: {a},web: {flag(web)},ios: {flag(ios)},mac: {flag(macos)})=={b}' for a,b in zip(steps,steps[1:])))
    add('end',' and '.join(f'xcli_dev_finish(once: {flag(o)},host: {h},sim: {flag(s)},web: {flag(w)})=={n}' for o,h,s,w,n in [(1,3,0,0,18),(1,1,0,0,19),(1,2,1,0,20),(0,3,0,0,21),(0,0,1,1,22)]))
    add('report',' and '.join(f'xcli_dev_report(passed: {flag(o)},index: {i},count: 1)=={n}' for o,i,n in [(1,0,32),(0,0,33),(1,1,1),(0,1,0),(1,2,0)]))
    add('browser',' and '.join(f'xcli_browser(os: {lit(os)})=={i}' for i,os in enumerate(['other','macos','linux','windows'])))
    return tests


def mutations(run,batch,body,tests):
    seeds=[
        ('app','op==1 and not ok: next=10','op==1 and ok: next=10','gate0_32'),
        ('web pick','pick and st[1]==1','pick and st[1]==2','gate1_18'),
        ('mac pick','pick and st[1]==3','pick and st[1]==2','gate3_18'),
        ('tty','st[2]==0: next=13','st[2]!=0: next=13','gate0_2'),
        ('once','if st[1]==3: next=15','if st[1]==2: next=15','gate3_1'),
        ('cleanup','if not ok: st[6]=1','if ok: st[6]=1','once3'),
        ('findings','if st[5]<count','if st[5]<=count','once3'),
        ('target','if st[1]==2: next=5','if st[1]==1: next=5','once6'),
        ('sim refusal','if not ok: next=7','if not ok: next=6','once5'),
        ('summary','if sim: return 20','if sim: return 19','end'),
        ('host','has: hosted,s: host','has: not hosted,s: host','json15'),
        ('escapes','s: name,edit d:','s: runtime,edit d:','json15'),
        ('null','b"null"): return -1','b"none"): return -1','json0'),
        ('warnings','index<=count','index<count','report'),
        ('web','op==18 and st[1]!=3','op==18 and st[1]==3','loop4'),
        ('restore','if st[3]!=0: return 45','if st[3]==0: return 45','loop1'),
        ('quit','key==113','key==114','loop0'),
        ('manual','key==114','key==115','loop6'),
        ('ctrl','key==3','key==4','loop10'),
        ('sleep','if ms>=300','if ms>300','loop8'),
        ('browser','b"windows"','b"win32"','browser'),
        ('callback','if op<=2 and ios','if op<2 and ios','reload7'),
        ('failure','b"exact dev: build failed ("','b"build failed ("','line33'),
        ('help','b"app.contract"','b"app.contracts"','line1'),
        ('mac text','b"exact dev (macOS): running "','b"exact dev (macOS) running "','line63')]
    return batch.refuse(run,body,tests,['command','interactive','lines'],[(a,b,c,'dev_'+d) for a,b,c,d in seeds],4,'dev')
