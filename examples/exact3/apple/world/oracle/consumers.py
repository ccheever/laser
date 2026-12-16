"""Compile independent answer changes into the real Rust call sites.

An external immutable byte per site selects an ordinary or changed answer.
Only a live dependency can keep a load of that byte in optimized code.
A second byte selects a discarded change as a negative control.
"""
import os,re,sys
from pathlib import Path
from native import prepare

def perturb(src):
    bindings=src/'k.rs'
    abi=bindings.read_text()
    fields={m[1]:re.findall(r'pub (\w+): (\w+),',m[2]) for m in
            re.finditer(r'pub struct (\w+) \{([^}]+)\}',abi)}
    returns=dict(re.findall(r'^pub fn (aw_\w+)\(.*?\) -> Result<(\w+),',abi,re.M))
    def change(ty,place):
        if ty in fields:
            return ''.join(change(t,place+'.'+name) for name,t in fields[ty])
        if ty in ('f32','f64'): return f'{place}=-{place};'
        assert ty in ('bool','i32','u32','i64','u64','u8'),ty
        return f'{place}=!{place};'
    hooks=[]
    sites={}
    for stem in ('clocks','store','host','rendered','ffi','hosted','lib'):
        file=src/(stem+'.rs')
        text=file.read_text()
        matches=[]
        for m in re.finditer(r'\b(?:(?:crate::)?k::)?(aw_\w+)\(',text):
            name=m[1]
            if name not in returns: continue
            end=m.end()
            depth=1
            while depth:
                depth+=(text[end]=='(')-(text[end]==')')
                end+=1
            unwrap=re.match(r'\s*\.unwrap\(\)',text[end:])
            if not unwrap:
                # lib also defines two unrelated methods with these names.
                assert stem=='lib' and name in ('aw_take','aw_caps'),(stem,name)
                continue
            end+=unwrap.end()
            key=f'{stem}_{name}_{1+sum(x==(stem,name) for x in sites.values())}'
            sites[key]=(stem,name)
            ty=returns[name]
            # The state and view setters return flags for other event kinds.
            # These particular consumers use the edited record instead.
            edit={'hosted_aw_state_1':('AwScene','self.scene'),
                  'hosted_aw_state_2':('AwScene','self.scene'),
                  'hosted_aw_state_4':('AwScene','self.scene'),
                  'lib_aw_observe_view_2':('AwView','*view')}.get(key)
            if edit: ty=edit[0]
            hooks.append(f'''
#[inline(always)]
pub fn probe_{key}(mut v:{ty})->{ty} {{
    extern "C" {{ static flip_{key}:u8; static stale_{key}:u8; }}
    let mut ignored=v;
    if unsafe {{stale_{key}}}!=0 {{ {change(ty,"ignored")} }}
    if unsafe {{flip_{key}}}!=0 {{ {change(ty,"v")} }}
    v
}}
''')
            matches.append((m.start(),end,key,edit))
        for begin,end,key,edit in reversed(matches):
            if edit:
                place=edit[1]
                text=text[:end]+f'; {place}=crate::k::probe_{key}({place})'+text[end:]
                continue
            text=text[:begin]+f'crate::k::probe_{key}('+text[begin:end]+')'+text[end:]
        file.write_text(text)
    bindings.write_text(abi+'\n'.join(hooks))
    # The built-in surface uses no absence topic, so also instantiate a
    # consumer that delivers the away value to a registered topic.
    with (src/'hosted.rs').open('a') as extra:
        extra.write('''
struct TopicSurface;
impl WorldSurface for TopicSurface {
    fn command_topic(&self)->&str { "input" }
    fn record(&mut self,_:&exact_game_core::Sim)->Option<String> { None }
    fn absence_topic(&self)->Option<&str> { Some("absence") }
}
fn publish_absence(w:&mut HostedWorld<TopicSurface>) { w.tell_absence(); }
''')
    return sites

def compile_sites(tree,work,run):
    dst=tree('consumers')
    prepare(dst,work)
    sites=perturb(dst/'apple/world/src')
    import csv
    with Path('oracle/consumer-sites.tsv').open() as file:
        listed=list(csv.DictReader(file,delimiter='\t'))
    assert len(listed)==len(sites) and {r['site'] for r in listed}==set(sites),'K call inventory changed'
    platform='apple' if sys.platform=='darwin' else 'nonapple'
    skipped=sorted(r['site'] for r in listed if r['platform'] not in (platform,'both'))
    ll=work/'consumers.ll'
    ll.unlink(missing_ok=True)
    saved=os.environ.copy()
    try:
        os.environ['RUSTFLAGS']=(saved.get('RUSTFLAGS','')+' --cfg exact_game_two_contacts').strip()
        if sys.platform=='darwin': os.environ['RUSTFLAGS']+=' --cfg exact_world_snapshot'
        os.environ['CARGO_TARGET_DIR']=str(Path(saved['CARGO_TARGET_DIR'])/'two-contacts')
        run('cargo','rustc','--offline','--locked','-p','exact-apple-world','--lib','--features','fixture','--',
            '--emit=llvm-ir='+str(ll),'-Copt-level=2','-Cdebuginfo=0','-Ccodegen-units=1','-Clink-dead-code=yes',cwd=dst/'game')
    finally:
        for key in ('CARGO_TARGET_DIR','RUSTFLAGS'):
            if key in saved: os.environ[key]=saved[key]
            else: os.environ.pop(key,None)
    # link-dead-code retains the probe definitions. Only loads in actual
    # consumers after inlining can count. A call in a helper alone never can.
    code=re.sub(r'^define [^\n]*probe_\w+[^\n]*\{.*?^}', '',ll.read_text(),flags=re.M|re.S)
    loads=set(re.findall(r'\bload [^\n]*?@(flip_\w+|stale_\w+)',code))
    assert not any(n.startswith('stale_') for n in loads),sorted(n for n in loads if n.startswith('stale_'))
    live=sorted(n[5:] for n in loads)
    missing=sorted(set(sites)-set(live))
    print('observed changes',len(live),'of',len(sites),'absent',missing,flush=True)
    discarded=sorted(set(missing)-set(skipped))
    return dict(live=live,skipped=skipped,discarded=discarded,sites=len(sites),
                stale_controls=len(live),ok=missing==skipped)
