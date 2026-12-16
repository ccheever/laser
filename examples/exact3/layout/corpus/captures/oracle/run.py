from group import *
from source import *

from vendor import check_base
if sys.argv[1:2] not in (['replay'],['sweep']): check_base()
from fixed import imports, suite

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
    # Instrument the two stock modules only inside this diagnostic executable.
    # An unarmed hook has no effect on differential answers.
    def observed_module(extra):
        def patch(src):
            head=r'(?m)^ *(?:pub(?:\(crate\))? )?fn (\w+)[^{]*\{'
            return re.sub(head,lambda m:m[0]+' crate::original("'+m[1]+'");',src)+'\n'+extra+'\n'
        return patch
    exe=compile_oracle('captures_native',source,{
        'captures.rs':observed_module(read('pairs')+read('access')),
        'browser.rs':observed_module(probe)},libraries=['captures'])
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
    discarded=[]
    for name in names:
        log=run(exe,name,env=env,failure=True)
        assert ('no K result for '+name).encode() in log,(name,log[-600:])
        refused.append(name)
        log=run(exe,'discard-'+name,env=env,failure=True)
        assert ('stock fallback for '+name).encode() in log,(name,log[-600:])
        discarded.append(name)
    ans['bypass']=dict(entries=len(names),refused=len(refused),names=refused,discard_refused=len(discarded))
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
assert len(witnesses)==len(faults)
faults={name:(w,*pair) for w,(name,pair) in zip(witnesses,faults.items())}
faults.update({
    "stream non-digit":("stream_number_edges","if c<48 or c>57: return false","if false: return false"),
    "stream arity":("stream_arity","q[1]==0 and i<10: values[i]=v","q[1]==0 and i<=10: values[i]=v"),
    "trailing dot":("temporary_components","if end-start!=1 or path[start]!=46: break","if true: break"),
    "scroll height":(415," or dst[p+6]<0",""),
    "hour length":(418,"value.len==4","value.len>=4"),
    "observation bytes":("browser_session_observation","observation.eq_at(0, startup)","true"),
    "stored key bytes":(391,"not file.eq_at(tab+1, key.as_slice())","false"),
    "drift bytes":("capture_drift_digest","not digest.eq_at(0, key.as_slice())","false"),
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

if sys.argv[1:]==['build']:
    # No Rust source or generated Rust data is required for either target.
    p=OUT/'captures.lsrk'
    p.write_text(imports+production('captures'))
    print(dict(native=native(p),wasm=wasm(p)))
    sys.exit()
if sys.argv[1:]==['joined']:
    from portable import joined
    joined()
    sys.exit()
if sys.argv[1:]==['challenge']:
    print(len(challenges()),'rejected')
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
    raise SystemExit('usage: check.sh [full|build|bench|replay|joined|challenge|harvest|sweep MODULE]')
tests=suite(list(map(json.loads,lzma.decompress((folder/'cases.jsonl.xz').read_bytes()).splitlines())))
code=imports+production('captures')
if sys.argv[1:]==['replay']:
    print(test(code+'\n'+tests,tests.count('pub fn test_lc_')))
    sys.exit()
from pins import verify_samples
sample=verify_samples(code,tests)
# The enlarged stack is for the replay executable only.
verify('captures',modules,suite,{},extra,imports=imports,support=support(),wasm_stack=1048576)
from integrate import integrated
from portable import exercise
from check import build
from roundtrip import compare
path=folder.parent/'evidence.json'
report=json.loads(path.read_text())
p=OUT/'captures.lsrk'
# group.verify already installed the bulk-memory compiler wrapper.
production_counts=build(p,'--target=wasm32','-o',p.with_suffix('.wasm'))
report['production_wasm']=dict(build=production_counts,**exercise(p))
report['mutations']=challenges()
report['vectors_sha256']=hashlib.sha256((folder/'cases.jsonl.xz').read_bytes()).hexdigest()
report['sweep']=sample
report['rung3']=integrated(report['differential']['bypass']['names'])
report['synthetic_cli']=compare()
report['commands']=COMMANDS
path.write_text(json.dumps(report,indent=2)+'\n')
print(report['replay'],len(report['mutations']),'mutations refused',flush=True)
if not report['rung3']['passed']:
    print('Matched upstream corpus failure. No rung 3 claim.',flush=True)
