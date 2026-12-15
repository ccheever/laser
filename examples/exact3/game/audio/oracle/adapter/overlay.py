"""Build a disposable Cargo overlay. Leave all test modules byte-identical."""
from pathlib import Path
import os, re
s=Path(os.environ['S'])
root=Path(os.environ['R'])/'src'
dest=s/'overlay/game/audio/src'
here=Path(__file__).parent
def read(name): return (root/(name+'.rs')).read_text()
def bridge(name): return (here/(name+'.rs')).read_text()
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
lib+='\nextern crate audio_ffi as k;\n'
lib=lib[:lib.index('impl Voice {')]+bridge('builders')+lib[lib.index('/// The entity that hears'):]
lib=lib[:lib.index("pub struct Shot<'w>")]+bridge('shot')+lib[lib.index('/// A way a piece'):]
put('lib',lib)
modal=method(read('modal'),'synthesize_modal_impact','''
    let shape=crate::k::ga_impact(params.rate,params.duration_s).unwrap();
    let n=shape as u32 as usize;
    let rate=(shape>>32) as u32;
    let mut mix=vec![0.;n];
    let mut pcm=vec![0;n];
    assert_eq!(crate::k::ga_synthesize(params.material as u32,rate,params.size_scale,params.impulse,&mut mix,&mut pcm).unwrap() as usize,n);
    Samples::mono(rate,pcm.into_iter().map(|x|x as i16).collect::<Vec<_>>())''')
put('modal',method(modal,'estimate_zero_crossing_hz','crate::k::ga_crossings(samples.rate,&samples.data.iter().copied().map(i32::from).collect::<Vec<_>>()).unwrap()'))
f=read('facts')
f=f[:f.index('fn linear_to_dbfs')]+bridge('facts')+'\nimpl AudioFacts {\n    '+f[f.index('pub fn check('):]
f=f.replace('let mut errors', 'let (flags,latency)=self.verdict(expect); let mut errors')
for i,test in enumerate(['expect.no_clipping && self.clipped_samples > 0','expect.require_audible && self.silent','self.loop_seam_delta > max_seam','self.dc_offset.abs() > max_dc','self.dropped_voices > max_dropped','self.late_commands > max_late']):
    f=f.replace('if '+test+' {',f'if flags & {1<<i} != 0 {{')
f=f.replace('match self.first_onset_sample','match flags & 64').replace('None => errors','64 => errors').replace('Some(onset) =>','_ =>').replace('let latency = onset.saturating_sub(trigger_sample);','').replace('if latency > max_latency','if flags & 128 != 0')
f=method(f,'clean_audible','''let mut e=[0;7]; crate::k::ga_clean_audible(&mut e).unwrap();
 Self {no_clipping:e[0]&1!=0,require_audible:e[0]&2!=0,max_loop_seam:(e[0]&4!=0).then(||from(e[1])),max_dc_offset:(e[0]&8!=0).then(||from(e[2])),max_dropped_voices:(e[0]&16!=0).then_some(e[3] as _),max_late_commands:(e[0]&32!=0).then_some(e[4] as _),max_onset_latency:(e[0]&64!=0).then_some((e[5],e[6]))}''')
put('facts',f)
put('rows',bridge('rows'))
put('lib',lib+'\nmod rows;\n')
c=read('command')
c=c[:c.index('pub(crate) fn div_u32')]+bridge('stream')+'\n'+c[c.index('pub struct Commands;'):]
c=method(c,'of','''match owner {
    Owner::Entity(e)=>VoiceKey::Entity(*e),
    Owner::Instance{scope,key}=>VoiceKey::Instance(k::ga_key_of(scope.0 as _,scope.1 as _,key).unwrap())
}''')
c=method(c,'from_delivery','deliver(delivered)')
c=c[:c.index('fn poses(')]+bridge('world')+c[c.index('impl VoiceKey {'):]
put('command',c)
put('wire',bridge('wire')+tests('wire'))
exec((here/'bank.py').read_text())
m=read('mixer')
types=m[m.index('/// What a span'):m.index('struct Bus {')]
put('mixer',method(types,'digest','crate::k::ga_digest(&self.samples).unwrap()')+bridge('mixer'))
put('lib',(dest/'lib.rs').read_text().replace('mod voice;', ''))
