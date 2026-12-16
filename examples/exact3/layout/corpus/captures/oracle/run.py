from group import *
from source import *

from vendor import check_base
if sys.argv[1:2] not in (['replay'],['sweep']): check_base()
imports=join(['shared.lsrk','shared/keys.lsrk','shared/declarations.lsrk','shared/frames.lsrk','shared/messages.lsrk','shared/captures.lsrk','shared/session.lsrk','shared/files.lsrk','ledger/shape.lsrk','frames/geometry.lsrk','frames/ranges.lsrk','frames/box_page.lsrk'])+'\n'+production('styles')+'\n'+production('generator')+'\n'

def suite(data):
    src=[(folder/'replay.lsrk').read_text()]
    for i,(tag,*row) in enumerate(data):
        if tag=='temp':
            call=f'lcc_check_temp(path: {raw(row[0])}, expected: {raw(row[1])})'
        elif tag=='request':
            docs,names,value=row
            buf=b''
            ends=[]
            for item in docs+(names or []):
                buf+=item.encode()
                ends.append(len(buf))
            call=f'lcc_check_request(s: {raw(value)}, input: {raw(buf)}, offsets: {words(ends)}, count: {len(docs)}, computed: {str(names is not None).lower()})'
        elif tag=='reply':
            call=' and '.join(f'lcc_check_reply(s: {raw(row[0])}, expected: {raw(row[1])}, count: 1, strict: {flag})' for flag in ['true','false'])
        elif tag=='commit':
            call=f'lcc_check_rows_commit(dev: {raw(row[0])}, held: {raw(row[1])}, script: LCC_SCRIPT)'
        elif tag=='rows':
            dev,held,error=row
            call=f'lcc_check_rows(dev: {raw(dev)}, held: {raw(held)}, script: LCC_SCRIPT, error: {raw(error)})'
        elif tag=='script':
            src.insert(0,f'const LCC_SCRIPT: Slice[u8]={raw(row[0])}\n')
            continue
        elif tag=='path':
            c,t,value=row
            call=f'lcc_path(corpus: {c}, set_id: {t}, expected: {raw(value)})'
        elif tag=='rotation':
            value,ok,n=row
            call=f'lcc_rotation(value: {raw(value)}, ok: {str(ok).lower()}, expected: {n})'
        elif tag=='frame':
            browser,s,full,compared,error=row
            buf=b''
            ends=[]
            for f in ([s] if browser else s.split('\t')):
                buf+=f.encode()
                ends.append(len(buf))
            call=f'lcc_check(s: {raw(buf)}, offsets: {words(ends)}, browser: {str(browser).lower()}, full: {raw(full)}, compared: {raw(compared)}, error: {raw(error)})'
        elif tag=='pair':
            c,dev,held,identity=row
            call=f'lcc_pair(corpus: {c}, dev: {raw(dev)}, held: {raw(held)}, expected: {raw(identity)})'
        elif tag=='sample':
            c,set_id,r,v=row
            call=f'lcc_sample(corpus: {c}, set_id: {set_id}, rotation: {r}, expected: {words(v)})'
        elif tag=='valid':
            s,ok=row
            call=f'lc_captures_is_digest({raw(s)})=={str(ok).lower()}'
        else:
            if tag=='hex': a,b,c,k,out=row[0],'','',0,row[1]
            else:
                a,b,c,host,out=row
                k=1+host
            call=f'lcc_hash(a: {raw(a)}, b: {raw(b)}, c: {raw(c)}, kind: {k}, expected: {raw(out)})'
        src.append(f'pub fn test_lc_captures_{i}() -> bool:\n\tfacets fuel\n\treturn {call}\n')
    return '\n'.join(src)

def extra():
    import re
    binding=(OUT/'captures.rs').read_text()
    observed,n=re.subn(r'(let st = unsafe \{ laser_lc_(?:captures|browser)_.*?;)',r'\1 crate::hit();',binding)
    assert n>0
    (OUT/'observed.rs').write_text(observed)
    adapter=read('adapter').replace('let n = k::lc_captures_parse_frames','if std::env::args().nth(1).as_deref()==Some("skip") {return Ok(Vec::new())} let n = k::lc_captures_parse_frames')
    assert 'args().nth(1)' in adapter
    adapters=''.join(p.read_text() for p in sorted((folder/'adapter').glob('*.rs')))
    adapters=adapters.replace("browser::Browser", "port_browser::Browser")
    source='mod adapter {'+support()+adapter+read('store')+adapters+'}\nuse adapter as lc_captures; mod port_browser {'+read('browser')+'}\n'+read('native')+read('process')+read('entry')
    browser=(SRC/'browser.rs').read_text()
    suffix=browser[browser.index('        let cases = output'):browser.index('\n    }\n}',browser.index('        let cases = output'))]
    probe="""pub fn lc_response(s:&str,documents:&[&Node])->Result<Vec<Result<Frames,String>>,String>{
    let output: Value=serde_json::from_str(s).map_err(|e|format!("invalid browser response: {e}"))?;
    """+suffix+'\n}'
    probe+='\nimpl Browser {pub fn lc_request(&mut self, v:Value)->Result<Value,String>{self.request(v)}}'
    exe=compile_oracle('captures_native',source,{'captures.rs':read('pairs')+read('access'),'browser.rs':probe},libraries=['captures'])
    child=OUT/'child'
    child.mkdir(exist_ok=True)
    peer=child/'bun'
    peer.write_text(f'#!{sys.executable}\n'+(folder/'child.py').read_text())
    peer.chmod(0o755)
    ans=json.loads(run(exe,env={'PATH':str(child)+os.pathsep+os.environ['PATH'],'LC_CHILD':str(child)}))
    assert b'parser bypass' in run(exe,'skip',failure=True)
    ans['parser_bypass_refused']=True
    env={'PATH':str(child)+os.pathsep+os.environ['PATH'],'LC_CHILD':str(child),'EXACT_CORPUS_ROTATION':'31'}
    names=json.loads(run(exe,'all',env=env).splitlines()[-1])
    forwards=re.findall(r"^        '(\w+)[(<]",(folder/'overlay.py').read_text(),re.M)
    browser_entries=re.findall(r'^(?:    pub fn |    pub\(crate\) fn |pub\(crate\) fn |    fn )(\w+)\(',read('browser'),re.M)
    public=[m for m in browser_entries if m not in ('line','capture_html','exchange')]
    assert sorted(names)==sorted(forwards+public),(names,forwards,public)
    refused=[]
    for name in names:
        log=run(exe,name,env=env,failure=True)
        assert ('no K result for '+name).encode() in log,(name,log[-600:])
        refused.append(name)
    ans['bypass']=dict(entries=len(names),refused=len(refused),names=refused)
    return ans

faults={
    'directory':('b"data/"','b"files/"'),
    'seconds':('seconds/3600','seconds/3599'),
    'column header':('b"5", edit dst:, edit state: pos.as_mut_slice()', 'b"4", edit dst:, edit state: pos.as_mut_slice()'),
    'mixed':('return -5\n\toffsets[0]', 'return -4\n\toffsets[0]'),
    'length':('if field.len!=32','if field.len!=31'),
    'prefix':('let hash=sha256_digest(msg: bytes)','let hash=sha256_digest(msg: b"")'),
    'rotation':('rotation%LC_CAPTURES_ROTATIONS','rotation%31'),
    'separator':('work[first.len]=0','work[first.len]=1'),
    'inline':('if compared and (flags&8)!=0','if compared and (flags&4)!=0'),
    'sign':('if negative: dst[pos+n]=0-%as_i32(v)','if negative: dst[pos+n]=as_i32(v)'),
    'port':('n!=10 or dst[p+9]<0','n!=10 or dst[p+9]< -1'),
    'minimum':('if kind==2 and count<2','if kind==2 and count<1'),
    'order':('s[start]==116 and (flags&12)==0','s[start]==116 and (flags&4)==0'),
    'missing box':('if fields[0]==0: return -4','if fields[0]==0: return -3'),
    'unit':('if bad: return -8','if bad: return -7'),
    'rectangle':('if status<0: return status\n\t\tdst[1]=3','if status<0: return status\n\t\tdst[1]=1')
}
witnesses=[57,93,44,35,383,387,377,388,114,161,105,113,111,125,127,137]
faults={name:(w,*pair) for w,(name,pair) in zip(witnesses,faults.items(),strict=True)}
faults.update({
    'slot reuse':('flow_all','if validate: n=14','if validate: n=13'),
    'seal pair':('flow_record','if phase==4: next=5','if phase==4: next=7'),
    'list rebase':('transfer_boxes','dst[used+r]=src[first+r]', 'dst[used+r]=0'),
    'absolute path':('path_absolute','name.len==0 or name[0]!=47','name.len==0 or name[0]==47'),
    'signed seed':(392,'file.take(tab).tail(start), is_signed: false','file.take(tab).tail(start), is_signed: true'),
    'held row':(391,'end-payload!=33 or not lc_captures_is_digest(file.take(end).tail(payload+1))','true'),
    'commit both':(391,'if status!=0: return status','if true: return status'),
    'exact response storage':(15,'ends.len<s.len or tape.len<s.len','ends.len<=s.len or tape.len<s.len'),
    'row seed':(51,'number[0]!=seed','number[0]==seed'),
    'generated HTML':(56,'shell: true, calc: false','shell: false, calc: false'),
    'document key':(56,'first: v2, observation:','first: v4, observation:'),
    'box count':(54,'as_u32(frames[used])!=boxes[0]','as_u32(frames[used])==boxes[0]'),
    'record size':(35,'lengths[0]=as_u32(n)','lengths[0]=as_u32(n)+1'),
    'browser startup':('browser_session','b"src/browser-columns.mjs"','b"src/browser.mjs"'),
    'file reply':('capture_files','req.first==2','req.first==1'),
    'temporary':(31,'if path[i]==46','if path[i]==47'),
    'request names':(5,'if computed:', 'if not computed:'),
    'reply count':(15,'if boxes!=counts[i]','if boxes==counts[i]'),
    'gutter':(19,'if strict and first_error!=0','if not strict and first_error!=0'),
    'syntax':(20,'b"EOF while parsing a list"','b"array"'),
    'style diagnostic':('browser_styles_error','b"boolean `"','b"bool `"'),
    'styles':('browser_styles','lengths[n]=0xffffffff','lengths[n]=0'),
    'rotation version':('browser_batches','job[2]=2','job[2]=1'),
    'batch':('browser_batches','remaining>LC_CAPTURES_BATCH','remaining<LC_CAPTURES_BATCH'),
    'redaction':('capture_redact','if set_id==1:\n\t\treturn lc_ranges_copy(s: b"held-out capture','if set_id==0:\n\t\treturn lc_ranges_copy(s: b"held-out capture'),
    'development drift':('capture_drift','if diff[1]==0: return 0','if diff[1]!=0: return 0'),
    'held drift':('capture_drift','counts[f]+=1','counts[f]+=2'),
    'body':('capture_body','if set_id==0:\n\t\tlet size=lc_captures_render_frames','if set_id==1:\n\t\tlet size=lc_captures_render_frames')
})
def challenges():
    from mutants import challenge
    tests=suite(list(map(json.loads,lzma.decompress((folder/'cases.jsonl.xz').read_bytes()).splitlines())))
    return challenge(imports+production('captures'),tests,faults)

if sys.argv[1:]==['joined']:
    from portable import joined
    joined()
    sys.exit()
if sys.argv[1:]==['challenge']:
    print(len(challenges()),'rejected')
    sys.exit()
if sys.argv[1:2]==['sweep']:
    from mutants import exercise
    tests=suite(list(map(json.loads,lzma.decompress((folder/'cases.jsonl.xz').read_bytes()).splitlines())))
    resource.setrlimit(resource.RLIMIT_CPU,(50,51))
    exercise(sys.argv[2],imports+production('captures'),tests)
    sys.exit()
if sys.argv[1:]==['bench']:
    from measure import bench
    bench(imports+production('captures'))
    sys.exit()
if sys.argv[1:]==['harvest']:
    exe=compile_oracle('captures_vectors',support()+read('vectors'),modules)
    (OUT/'fresh.xz').write_bytes(lzma.compress(run(exe)))
    sys.exit()
if sys.argv[1:] not in ([],['full'],['replay']):
    raise SystemExit('usage: check.sh [full|bench|replay|joined|challenge|harvest|sweep MODULE]')
# The full test index contains 24,000 u64 words. This larger stack
# is for the replay executable only. Production builds use the default.
verify('captures',modules,suite,{},extra,imports=imports,support=support(),wasm_stack=1048576)
if sys.argv[1:]!=['replay']:
    from integrate import integrated
    path=folder.parent/'evidence.json'
    report=json.loads(path.read_text())
    report['mutations']=challenges()
    report['vectors_sha256']=hashlib.sha256((folder/'cases.jsonl.xz').read_bytes()).hexdigest()
    from pins import verify_samples
    tests=suite(list(map(json.loads,lzma.decompress((folder/'cases.jsonl.xz').read_bytes()).splitlines())))
    report['sweep']=verify_samples(imports+production('captures'),tests)
    report['rung3']=integrated(report['differential']['bypass']['names'])
    from roundtrip import compare
    report['synthetic_cli']=compare()
    report['commands']=COMMANDS
    path.write_text(json.dumps(report,indent=2)+'\n')
    print(report['replay'],len(report['mutations']),'mutations refused',flush=True)
    if not report['rung3']['passed']:
        print('Matched upstream corpus failure. No rung 3 claim.',flush=True)
