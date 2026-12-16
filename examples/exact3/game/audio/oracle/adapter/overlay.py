"""Build a disposable Cargo overlay. Leave all test modules byte-identical."""
from pathlib import Path
import os, re
s=Path(os.environ['S'])
root=Path(os.environ['R'])/'src'
dest=s/'overlay/game/audio/src'
here=Path(__file__).parent
def read(name): return (root/(name+'.rs')).read_text()
def bridge(name):
    src=(here/(name+'.rs')).read_text()
    if 'STATIC_REASONS' in src:
        # Rust DecodeError and Source::refusal require &'static str.
        text=(here.parent.parent/(name+'.lsrk')).read_text().split('pub fn ga_'+name+'_reason(')[1].split('\n\n')[0]
        table=['""']
        for code,literal in re.findall(r'if code==(\d+): .*src: b("[^"]*")',text):
            assert int(code)==len(table)
            table.append(literal)
        assert len(table)>1
        src=src.replace('STATIC_REASONS','['+','.join(table)+']')
    return src
def put(name,body): (dest/(name+'.rs')).write_text(body)
def method(src,name,body,start=0):
    m=re.search(r'\bfn '+name+r'\b[^{]*\{',src[start:])
    i=start+m.end()
    depth=1
    for j in range(i,len(src)):
        depth+=(src[j]=='{')-(src[j]=='}')
        if not depth: return src[:i]+'\n'+body+'\n'+src[j:]
    raise ValueError(name)
def tests(name): return read(name)[read(name).index('#[cfg(test)]\nmod tests'):]
put('reverse',bridge('reverse')+tests('reverse'))
put('ledger',bridge('ledger'))
lib=method(read('lib'),'fixed','''match k::ga_fixed(x).unwrap() {
    u32::MAX=>refusal::raise(refusal::ratio(what,x)),
    value=>value
}''').replace('self.0 as f32 / ONE','k::ga_ratio(self.0).unwrap()')
lib=lib.replace('fnv1a(name.as_bytes())','k::named(name.as_bytes(),fnv1a(name.as_bytes()))')
lib+='\nextern crate audio_ffi as k;\n'
lib=lib[:lib.index('impl Voice {')]+bridge('builders')+lib[lib.index('/// The entity that hears'):]
lib=lib[:lib.index("pub struct Shot<'w>")]+bridge('shot')+lib[lib.index('/// A way a piece'):]
lib=lib.replace('{round, Vec3}','Vec3')
lib=lib[:lib.index('/// One in fixed point')]+lib[lib.index('/// The fixed-point form'):]
put('lib',lib)
modal=method(read('modal'),'synthesize_modal_impact','''
    let shape=crate::k::ga_impact(params.rate,params.duration_s).unwrap();
    let n=shape as u32 as usize;
    let rate=(shape>>32) as u32;
    let mut mix=vec![0.;n];
    let mut pcm=vec![0;n];
    assert_eq!(crate::k::ga_modal_finish(params.material as u32,params.rate,params.duration_s,params.size_scale,params.impulse,&mut mix,&mut pcm).unwrap(),shape);
    Samples::mono(rate,pcm.into_iter().map(|x|x as i16).collect::<Vec<_>>())''')
exec((here/'modes.py').read_text())
modal=method(modal,'new','let mut w=[0;2]; crate::k::ga_impact_defaults(&mut w).unwrap();Self{material,size_scale,impulse,duration_s:crate::rows::f(w[0]),rate:w[1] as _}')
modal=modal.replace('use exact_game_core::math::{exp, sin_cos};','')
put('modal',method(modal,'estimate_zero_crossing_hz','''let hz=crate::k::ga_crossings(samples.rate,&samples.data.iter().copied().map(i32::from).collect::<Vec<_>>()).unwrap();
    if hz<0.0 {panic!("slice index starts at 1 but ends at 0")}
    hz'''))
f=read('facts')
f=f[:f.index('fn linear_to_dbfs')]+bridge('facts')+f[f.index('/// Declarative assertions'):]
f=method(f,'clean_audible','''let mut e=[0;7]; crate::k::ga_clean_audible(&mut e).unwrap();
 Self {no_clipping:e[0]&1!=0,require_audible:e[0]&2!=0,max_loop_seam:(e[0]&4!=0).then(||from(e[1])),max_dc_offset:(e[0]&8!=0).then(||from(e[2])),max_dropped_voices:(e[0]&16!=0).then_some(e[3] as _),max_late_commands:(e[0]&32!=0).then_some(e[4] as _),max_onset_latency:(e[0]&64!=0).then_some((e[5],e[6]))}''')
put('facts',f.replace('use crate::{BusId, Rendered};','use crate::Rendered;').replace('use exact_game_core::math::ln;',''))
put('rows',bridge('rows'))
put('lib',lib+'\nmod rows;\n')
c=read('command')
c=c[:c.index('/// The first sample of a tick')]+bridge('stream')+'\n'+c[c.index('pub struct Commands;'):]
c=method(c,'of','''let mut pair=[0;2];
match owner {
    Owner::Entity(e)=>k::ga_voice_key(false,rows::pack(*e),&mut pair),
    Owner::Instance{scope,key}=>{
        // K hashes the key in parts, so no key length is held in 32 bits.
        let mut v=k::ga_key_begin(scope.0 as _,scope.1 as _,key.len() as u64).unwrap();
        for part in key.chunks(1<<30) { v=k::ga_key_part(&v,part).unwrap(); }
        k::ga_voice_key(true,k::ga_key_end(&v).unwrap(),&mut pair)
    }
}.unwrap();
match pair[0] {0=>Self::Entity(rows::entity(pair[1])),1=>Self::Instance(pair[1]),_=>unreachable!()}''')
c=method(c,'from_looks','pull(looks,Some(since),read,None,&[],None).0')
c=method(c,'from_poses','pull(looks,None,read,Some(since),placed,None).0')
c=method(c,'seeded','pull(looks,Some(since),read,Some(revision),placed,seed)',c.index('pub struct Commands;'))
c=method(c,'from_delivery','deliver(delivered)')
c=c[:c.index('fn poses(')]+bridge('world')+c[c.index('impl VoiceKey {'):]
c=method(c,'at','let mut stamp=[0;2];k::ga_command_at(at.0,&mut stamp).unwrap();Self{at:Tick(stamp[0]),offset:stamp[1] as _,kind}')
c=c.replace('use exact_game_core::data::Hasher;','').replace('{Pose, Vec3}','Vec3').replace('Change, Component','Component')
put('command',c)
put('wire',bridge('wire')+tests('wire'))
exec((here/'bank.py').read_text())
m=read('mixer')
types=m[m.index('/// What a span'):m.index('struct Bus {')]
types=method(types,'bus',"""
    for (i,(id,levels)) in self.levels.iter().enumerate() {
        if crate::k::ga_bus_query(id.0,bus.0,i as u64,self.levels.len() as u64).unwrap()==1 {
            return levels;
        }
    }
    let end=self.levels.len() as u64;
    match crate::k::ga_bus_query(0,bus.0,end,end).unwrap(){
        463=>panic!("the bus is registered with `Audio::bus`"),
        _=>unreachable!()
    }
""")
types=method(types,'master','self.bus(BusId(crate::k::ga_named(b"master").unwrap()))')
put('mixer',method(types,'digest','crate::k::ga_digest(&self.samples).unwrap()')+bridge('mixer'))
put('lib',(dest/'lib.rs').read_text().replace('mod voice;', ''))
errors=Path('refusal.lsrk').read_text()
arity=errors.split('pub fn ga_arity(')[1].split('\n\n')[0]
codes=''.join(f'{n}=>"E0{n}",' for n in re.findall(r'if code==(\d+):',arity))
capacity=re.search(r'const GA_RECEIPT: u32=(\d+)',errors)[1]
put('refusal',bridge('refusal').replace('STATIC_CODES => unreachable!(),',codes).replace('GA_RECEIPT',capacity))
