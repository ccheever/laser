"""Build an isolated overlay. Only replace implementation bodies, never tests."""
from pathlib import Path
import shutil,os,subprocess,re

d=Path(os.environ['TMPDIR'])
root=d/'integrated'
rust=Path(os.environ['RUST_TREE'])
stock=d/'stock'
src=root/'data/seam/src'
root.mkdir(exist_ok=True)
for item in ('logic/abi','apps/caltrain/data','plan','canvas','grants','js/value','num','motion','color'):
    path=root/item
    path.parent.mkdir(parents=True,exist_ok=True)
    if not path.is_symlink(): path.symlink_to(rust/item)
shutil.copytree(rust/'data/seam',root/'data/seam',dirs_exist_ok=True)
shutil.copy(stock/'Cargo.toml',root)
shutil.copy(stock/'Cargo.lock',root)
lib=root/'bindings'
lib.mkdir(exist_ok=True)
adapter=Path(__file__).parent
bindings=(d/'abi/seam.rs').read_text()
returns=dict(re.findall(r"(?m)^pub fn (\w+)\(.*?\) -> Result<(\w+), LaserError>",bindings))
def instrument(m):
    symbol=m[1]
    code=m[0]+'\n    if st==0 { crate::returned("'+symbol+'"); }'
    # Control runs perturb one ABI result. A Rust fallback returning the
    # original answer despite the perturbation must fail the check.
    poison={'seam_encoding_str':'u32::MAX','seam_grants_redacted':'0',
            'seam_failure_parse':'0','seam_grants_list':'0'}
    if symbol in poison:
        code+='\n    if std::env::var("SEAM_POISON").as_deref()==Ok("'+symbol+'") { out_ret='+poison[symbol]+'; }'
    # Perturb a scalar or a published field only after K succeeds.
    ty=returns.get(symbol)
    if symbol=='seam_request_new':
        # The method, stream bit and payload are written through loans.
        edit='fields[5]^=8;'
    elif ty=='bool':
        edit='out_ret=!out_ret;'
    elif ty in ('u8','u32','u64','i32','i64'):
        edit=f'out_ret=match mode {{1=>0,2=>1,3=>{ty}::MAX,4=>out_ret^1,_=>!out_ret}};'
    else:
        return code
    code+=f'\n    if st==0 {{let mode=crate::fault("{symbol}");if mode!=0 {{{edit}}}}}'
    return code
bindings,n=re.subn(r'(?m)^    let st = unsafe \{ laser_(\w+)\(.*? \};$',instrument,bindings)
assert n>0
(lib/'lib.rs').write_text(bindings+'\n'+(adapter/'trace.rs').read_text())
(lib/'Cargo.toml').write_text('[package]\nname="seam-k"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
(lib/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native='+str(d)+'");println!("cargo:rustc-link-lib=static=seam");println!("cargo:rerun-if-changed='+str(d/'libseam.a')+'");}')
with (root/'data/seam/Cargo.toml').open('a') as f:f.write('\nseam-k={path="../../bindings"}\n')
with (src/'lib.rs').open('a') as f:f.write('\nmod wire;\n')
(src/'wire.rs').write_text((adapter/'wire.rs').read_text().replace('exact_data_seam::','crate::')+(adapter/'convert.rs').read_text()+(adapter/'values.rs').read_text())
# Retirement has no inline tests. Its private representation changes
# to separate K slot ownership from the Rust read-loan lifetime.
assert '#[test]' not in (src/'retirement.rs').read_text()
changed=['retirement//'+name for name in ('instance','retire','eq','failure','strong_count','clone','drop','default')]
def watched(source,entries):
    for needle,id in entries:
        source,count=re.subn(r'(fn '+needle+r'\([^{}]*?\{)',r'\1 let _trace=seam_k::watch('+str(id)+');',source)
        assert count>0,needle
    return source

(src/'retirement.rs').write_text(watched((adapter/'retirement.rs').read_text(),
    [(name.rsplit('/',1)[1],i) for i,name in enumerate(changed)]))

def replace(file,name,body,scope=''):
    path=src/(file+'.rs')
    text=path.read_text()
    start=text.index(scope) if scope else 0
    sig=re.search(r'(?m)^( *)(?:pub(?:\(super\))? )?fn '+name+r'(?:<[^>]+>)?\(',text[start:])
    assert sig,(name,file)
    begin=text.index('{',start+sig.end())+1
    end=text.index('\n'+sig[1]+'}',begin)
    assert '#[test]' not in text[begin:end] and '#[test]' not in text[:begin]
    watch=f"let _trace=seam_k::watch({len(changed)}); "
    delayed={'query_pairs':'move ||{','hosted_call':'move |body:&[u8]|{','presence':'filter_map(|line|','launch_names':'filter_map(|line|','secrets':'filter_map(|line|'}
    if name in delayed and file in ('auth','source','grants'):
        marker=delayed[name]
        assert marker in body
        if marker.endswith('|'):
            body=body.replace(marker,marker+'{'+watch,1)
            body=body[:-1]+'})'
        else:
            body=body.replace(marker,marker+watch,1)
    else:
        body=watch+body
    path.write_text(text[:begin]+'\n'+sig[1]+'    '+body+text[end:])
    changed.append(f'{file}/{scope}/{name}')

def req(name,body,file="request",scope=""):
    replace(file,name,body,scope)
for bit,name in enumerate(['is_ordered','is_plain_http','has_effects','is_held','is_native','is_auth','is_process']):
    req(name,f'crate::wire::class(self)&{1<<bit}!=0','process' if bit==6 else 'request')
for name,key,w in [('body_from','FROM','false'),('body_to','TO','true')]:
    req(name+'_refusal',f'crate::wire::reason(crate::wire::{key},seam_k::seam_request_body(crate::wire::flags(self),self.method.as_bytes(),self.url.as_bytes(),self.{name}.as_deref().unwrap_or("").as_bytes(),{w}).unwrap())')
for name,mask in [('timeout','u32::MAX'),('idle_timeout','!16384u32')]:
    req(name+'_refusal',f'crate::wire::reason(crate::wire::TIME,seam_k::seam_request_timeout(crate::wire::flags(self)&{mask},self.url.as_bytes(),self.idle_timeout_ms.unwrap_or(0),self.timeout_ms.unwrap_or(0)).unwrap())')
req('ceiling_refusal','crate::wire::reason(crate::wire::LIMIT,seam_k::seam_request_ceiling(crate::wire::flags(self),crate::wire::limit(self)).unwrap())')
req('long_poll_refusal','let p=self.long_poll.as_ref()?;crate::wire::reason(crate::wire::POLL,seam_k::seam_request_long_poll(crate::wire::flags(self),self.method.as_bytes(),self.url.as_bytes(),p.cursor.as_bytes(),p.from.as_bytes()).unwrap())')
req('stream','let limit=seam_k::seam_request_stream(crate::wire::flags(&request),crate::wire::limit(&request)).unwrap();request.stream=true;request.http=HttpScheduling::Independent{max_response_bytes:limit};Answer::Later(request)','request','impl Answer {')
req('prefetch_refusal','seam_k::seam_request_http_prefetch(crate::wire::flags(self),self.method.as_bytes(),self.url.as_bytes()).unwrap().then(||crate::wire::http_reason(false))','request_http')
req('preload_refusal','(!seam_k::seam_request_http_preload(self.preload.as_ref()?.as_bytes()).unwrap()).then(||crate::wire::http_reason(true))','request_http')
req('protocols','self.protocols=crate::wire::offer(&self.url,names)?;Ok(self)','request_socket')
req('socket_url','seam_k::seam_request_socket_url(self.url.as_bytes()).unwrap()','request_socket')
req('protocols_refusal','seam_k::seam_request_socket_refusal(crate::wire::flags(self),self.url.as_bytes(),self.protocols.len().try_into().unwrap()).unwrap().then(||crate::wire::static_text(&["exactProtocols: only a WebSocket stream takes protocols"],|dst|seam_k::seam_request_socket_error(1,b"",dst)))','request_socket')
req('check_protocols','crate::wire::protocols(self)','request_socket')
req('upload_progress_refusal','let id=seam_k::seam_upload_refusal(crate::wire::flags(self),self.method.as_bytes(),self.url.as_bytes(),self.redirect as u32).unwrap();(id!=0).then(||crate::wire::static_text(crate::wire::UP,|dst|seam_k::seam_upload_reason(id,dst)))','upload')
req('upload_started','seam_k::seam_upload_started(self.event.as_bytes(),self.id.as_bytes()).unwrap()','upload')
req('sent','let mut v=[0;2];seam_k::seam_upload_sent(self.event.as_bytes(),self.id.as_bytes(),self.data.as_bytes(),&mut v).unwrap().then_some((v[0],v[1]))','upload')
req('upload_progress','crate::wire::upload(false,loaded,total)','upload','impl Message {')
req('upload_start','crate::wire::upload(true,0,0)','upload','impl Message {')
req('upload_progress','self.upload_progress=seam_k::seam_upload_enable(crate::wire::flags(&self)).unwrap()&128!=0; self','upload','impl Request {')
req('prefetch','self.prefetch=seam_k::seam_request_http_set_prefetch(crate::wire::flags(&self)).unwrap()&8192!=0; self','request_http')
req('preload','self.preload=Some(crate::wire::optional(name.len(),|dst|seam_k::seam_request_http_set_preload(name.as_bytes(),dst)).ok_or_else(||crate::wire::http_reason(true))?.into()); Ok(self)','request_http')
for cache,kind,variants,names in [('true','CacheMode','Unspecified Default NoStore Reload NoCache ForceCache OnlyIfCached','default no-store reload no-cache force-cache only-if-cached'),('false','Redirect','Follow Manual Error','follow manual error')]:
    family='cache' if cache=='true' else 'redirect'
    table=','.join('Self::'+v for v in variants.split())
    req('parse',f'let s=name.unwrap_or("").as_bytes();let id=seam_k::seam_request_http_mode({cache},name.is_some(),s).unwrap();[{table}].get(id as usize).copied().ok_or_else(||crate::wire::text(s.len()+64,|dst|seam_k::seam_request_http_error({cache},s,dst)))','request_http','impl '+kind+' {')
    req('name',f'crate::wire::word(self as u32,seam_k::seam_request_http_{family}_name,"{names}")','request_http','impl '+kind+' {')
replace('presence','from_word','[Self::Absent,Self::Plain,Self::Pending,Self::Locked].get(seam_k::seam_presence_parse(word).unwrap().wrapping_sub(1) as usize).copied()')
replace('presence','locked','seam_k::seam_presence_locked(self as u32+1).unwrap()')
replace('presence','word','crate::wire::word(self as u32+1,seam_k::seam_presence_name,"absent plain pending locked")')
replace('failure','name','crate::wire::word(self as u32+1,seam_k::seam_failure_name,"offline timeout refused shape storage error")')
replace('failure','from_name','Self::ALL.get(seam_k::seam_failure_parse(name.as_bytes()).unwrap().wrapping_sub(1) as usize).copied()')
replace('failure','of_kind','Self::ALL[(seam_k::seam_failure_of_kind(kind as u32).unwrap()-1) as usize]')
replace('failure','seam_error','let reason=reason.unwrap_or("");match seam_k::seam_failure_seam_error(failure.unwrap_or("").as_bytes(),reason.as_bytes()).unwrap(){0=>DataError::Unavailable(message),n=>DataError::Failed(Self::ALL[n as usize-1],message,reason.into())}')
replace('failure','exposed_code','let word=crate::wire::text(8+self.reason.len(),|b|seam_k::seam_failure_exposed_code(self.code as u32+1,self.reason.as_bytes(),b));[self.reason.as_str(),self.code.name()].into_iter().find(|s|*s==word).unwrap()')
import process
process.install(replace)
import network
network.install(replace,src,adapter)
import boundary
boundary.install(replace)
import state
state.install(replace)
import auth
auth.install(replace)
import fetch
fetch.install(replace)
import drawing
drawing.install(replace)
path=src/'store.rs'
text=path.read_text()
pos=text.index("impl Store {")
path.write_text(text[:pos]+(adapter/'store.rs').read_text()+text[pos:])
template=src/'fetch_template.rs'
exports='pub use exact_js_value::declared::{graphql_error, pointer};'
assert template.read_text().count(exports)==1
lookup=watched((adapter/'lookup.rs').read_text(),[("pointer<'a>",len(changed)),("graphql_error",len(changed)+1)])
template.write_text(template.read_text().replace(exports,lookup))
changed.extend(['fetch_template//pointer','fetch_template//graphql_error'])
import probes
probes.install(src)
subprocess.run(['cargo','metadata','--offline','--format-version=1'],cwd=root,check=True,stdout=subprocess.DEVNULL)
for f in (rust/'data/seam').rglob('*.rs'):
    candidate=root/f.relative_to(rust)
    if f.name.endswith('tests.rs') or 'tests' in f.parts: assert candidate.read_bytes()==f.read_bytes()
    elif '#[test]' in f.read_text(): assert candidate.read_text().removesuffix("\nmod wire;\n").split('#[test]',1)[1]==f.read_text().split('#[test]',1)[1]
print('\n'.join(changed))
