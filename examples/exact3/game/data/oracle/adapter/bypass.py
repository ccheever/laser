"""The adapter gate: every K call site, one fault at a time.

prepare: guarded.rs exports one `gd_X_at(site, ...)` wrapper per K function
and keeps the plain bindings private, and each call in the overlay is
rewritten to name its own site, `file:symbol:n` (the nth call of symbol in
that file). A call written any other way does not compile.

run: the sites must equal required.txt. For each site the probe must fail
when the site is bypassed (K never runs there), and must print other bytes
or fail when any one answer of that site is spoiled after K computes it:
the returned value, or one buffer or record K edits. A client that calls K
at a site and decides in Rust is refused by that site's spoil. A buffer
nothing reads after the call (scratch) is listed in unread.tsv with its
reason, and the gate checks that spoiling it indeed changes nothing.
"""
from pathlib import Path
import functools, os, re, subprocess, sys
print=functools.partial(print,flush=True)
d=Path(os.environ['S'])
here=Path(__file__).parent
root=d/'overlay/game/data/src'
if sys.argv[1]=='prepare':
    src=(d/'abi/gd.rs').read_text()
    # The environment selection is cached on first use in each client process.
    guard="""
fn gd_env(var: &'static str, cell: &'static std::sync::OnceLock<Option<String>>)->Option<&'static str> {
    cell.get_or_init(||std::env::var(var).ok()).as_deref()
}
fn gd_guard(site: &str)->bool {
    static BYPASS:std::sync::OnceLock<Option<String>>=std::sync::OnceLock::new();
    if gd_env("GD_BYPASS",&BYPASS)==Some(site) {
        eprintln!("bypassed {site}");
        return true;
    }
    false
}
fn gd_spoiled(site: &str, channel: &str)->bool {
    static SPOIL:std::sync::OnceLock<Option<String>>=std::sync::OnceLock::new();
    let Some(want)=gd_env("GD_SPOIL",&SPOIL) else { return false };
    let hit=match want.split_once('#') {
        Some((s,c))=>s==site && c==channel,
        None=>want==site && channel=="ret",
    };
    if hit { eprintln!("spoiled {site}#{channel}"); }
    hit
}
// A returned value is XORed with 1. A buffer or record K edits is bumped
// by 1 instead, which K's later calls on the same buffer cannot undo.
pub trait GdSpoil { fn gd_spoil(self)->Self; fn gd_bump(self)->Self; }
impl GdSpoil for bool { fn gd_spoil(self)->Self { !self } fn gd_bump(self)->Self { !self } }
macro_rules! gd_spoil_int { ($($t:ty),*) => { $(impl GdSpoil for $t {
    fn gd_spoil(self)->Self { self^1 }
    fn gd_bump(self)->Self { self.wrapping_add(1) }
})* } }
gd_spoil_int!(u8, u32, u64, i32, i64);
"""
    for name,body in re.findall(r'(?ms)^pub struct (GD\w+) \{\n(.*?)^\}',src):
        fields=re.findall(r'pub (\w+):',body)
        guard+=('impl GdSpoil for '+name+' { fn gd_spoil(mut self)->Self { '+' '.join(f'self.{f}=self.{f}.gd_spoil();' for f in fields)+' self }'
                +' fn gd_bump(mut self)->Self { '+' '.join(f'self.{f}=self.{f}.gd_bump();' for f in fields)+' self } }\n')
    src=src.replace('pub mod ffi {','pub mod ffi {'+guard)
    channels={}
    def wrap(m):
        name,params,ret=m[1],m[2],m[3]
        args=[p.split(':',1) for p in params.split(', ')] if params else []
        edited=[a for a,t in args if t.strip().startswith('&mut')]
        channels[name]=['ret']+edited
        spoil=''.join(
            f'    if gd_spoiled(site,"{a}") {{ for x in {a}.iter_mut() {{ *x=x.gd_bump(); }} }}\n'
            if t.strip().startswith('&mut [') else
            f'    if gd_spoiled(site,"{a}") {{ *{a}={a}.gd_bump(); }}\n'
            for a,t in args if a in edited)
        return (f'#[inline]\npub fn {name}_at(site: &str, {params}) -> Result<{ret}, LaserError> {{\n'
                f'    if gd_guard(site) {{ return Err(LaserError::ContractViolation); }}\n'
                f'    let mut out={name}({", ".join(a for a,_ in args)})?;\n'
                f'    if gd_spoiled(site,"ret") {{ out=out.gd_spoil(); }}\n{spoil}'
                f'    Ok(out)\n}}\n#[inline]\nfn {name}({params}) -> Result<{ret}, LaserError> {{')
    src,n=re.subn(r'(?m)^#\[inline\]\npub fn (gd_\w+)\((.*)\) -> Result<(\w+), LaserError> \{$',wrap,src)
    assert n and not re.search(r'(?m)^pub fn gd_\w+\((?!site: &str)',src), 'unwrapped binding'
    (d/'guarded.rs').write_text(src)
    rows=[]
    for p in sorted(root.glob('*.rs')):
        seen={}
        def site(m):
            seen[m[1]]=seen.get(m[1],0)+1
            name=f'{p.name}:{m[1]}:{seen[m[1]]}'
            rows.append((name,m[1]))
            return f'gd_ffi::{m[1]}_at("{name}", '
        text=re.sub(r'\b(?:k|gd_ffi)::(gd_[a-z0-9_]+)\(',site,p.read_text())
        assert '::gd_' not in re.sub(r'gd_ffi::gd_[a-z0-9_]+_at\("','',text), f'unrewritten K call in {p.name}'
        if not re.search(r'\bk::',text): text=text.replace('use gd_ffi as k;\n','')
        p.write_text(text)
    (d/'sites.tsv').write_text(''.join(f'{s}\t{" ".join(channels[f])}\n' for s,f in rows))
    sys.exit()
# The client is the probe and then the wide cases (inputs past 2^32
# bytes, the only route to some sites), each linked to stock Rust and to
# the overlay.
cases=['probe','wide']
expected=b''.join(subprocess.check_output([d/f'original-{c}']) for c in cases)
actual=b''.join(subprocess.check_output([d/f'adapter-{c}']) for c in cases)
if expected!=actual:sys.exit(f'client discrepancy {expected!r} {actual!r}')
sites={}
for line in (d/'sites.tsv').read_text().splitlines():
    s,ch=line.split('\t'); sites[s]=ch.split()
required=set((here/'required.txt').read_text().split())
if not sites or required!=set(sites):
    sys.exit(f'changed adapter call sites {sorted(required.symmetric_difference(sites))}')
unread={}
for line in (here/'unread.tsv').read_text().splitlines():
    if line and not line.startswith('#'):
        ch,why=line.split('\t',1); unread[ch]=why
known={f'{s}#{c}' for s,cs in sites.items() for c in cs}
if set(unread)-known: sys.exit(f'unread.tsv names no channel: {sorted(set(unread)-known)}')
# A fault that sends a client into a loop is a changed answer: the run
# stops after 20 seconds (each unfaulted client takes well under one) and
# counts as a failure.
class Out:
    def __init__(s): s.returncode=0; s.stdout=b''; s.stderr=b''
def run(var,value,mark):
    out=Out()
    for c in cases:
        try:
            one=subprocess.run([d/f'adapter-{c}'],env=dict(os.environ,**{var:value}),capture_output=True,timeout=20)
        except subprocess.TimeoutExpired as e:
            print('timed out',var,value,c)
            out.stderr+=e.stderr or b''; out.returncode=-1
            return (mark.encode() in out.stderr), out
        out.stdout+=one.stdout; out.stderr+=one.stderr
        out.returncode=out.returncode or one.returncode
    return (mark.encode() in out.stderr), out
missed,unused,false_unread=[],[],[]
refused=0
for s in sorted(sites):
    reached,out=run('GD_BYPASS',s,'bypassed '+s)
    if not reached or out.returncode==0: missed.append(s)
    else: refused+=1; print('refused bypass',s)
    for c in sites[s]:
        ch=f'{s}#{c}'
        reached,out=run('GD_SPOIL',ch,'spoiled '+ch)
        changed=reached and (out.returncode!=0 or out.stdout!=expected)
        if ch in unread:
            if changed: false_unread.append(ch)
            else: print('unread',ch,'--',unread[ch])
        elif changed: refused+=1; print('refused spoil',ch)
        else: unused.append(ch)
if missed: sys.exit(f'call sites the probe does not need: {missed}')
if unused: sys.exit(f'K answers not consumed by the probe: {unused}')
if false_unread: sys.exit(f'unread.tsv lists channels the probe reads: {false_unread}')
print(f'adapter gate: {len(sites)} call sites, {refused} faults refused, {len(unread)} unread scratch channels')
