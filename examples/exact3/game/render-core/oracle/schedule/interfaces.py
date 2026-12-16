"""Benchmarks using the same uninstrumented release harness as the joined frame."""
import os


def compile_pair(work, stock, overlay, target, compile_frame, compare_frames, name, main):
    source=work/(name+'.rs')
    source.write_text(main)
    # rustc drives the two small harnesses outside Cargo. The original
    # scene's components! uses the crate name in the declaration id.
    def build(workspace, binary):
        before=os.environ.get('CARGO_PKG_NAME')
        try:
            if name in ('payload','zero','buffers','msaa','named','lazy','allocation','hints'):
                os.environ['CARGO_PKG_NAME']='exact-game-render-core'
            compile_frame(workspace,binary,source)
        finally:
            if before is None:
                os.environ.pop('CARGO_PKG_NAME',None)
            else:
                os.environ['CARGO_PKG_NAME']=before
    flags=os.environ['RUSTFLAGS']
    try:
        os.environ['RUSTFLAGS']=flags.removesuffix(' -L'+str(target/'rc-ffi'))
        build(stock,'ship_'+name)
    finally:
        os.environ['RUSTFLAGS']=flags
    build(overlay,'joined_'+name)
    print('Interface benchmark',name,flush=True)
    compare_frames('ship_'+name,'joined_'+name)


def deadline(template):
    # Announce a deadline on every frame, count actual until calls and
    # ensure no earlier branch bypassed the callback. Time a full frame.
    return template.replace('struct Shadow;',"""use exact_game_core::Tick;
use std::{cell::Cell,rc::Rc};
struct Shadow(Rc<Cell<u32>>);""").replace('r.name("shadowed");','r.name("shadowed"); r.deadline();').replace(
    '    fn fit(','''    fn until(&self,_:ViewId)->Option<Tick>{
        self.0.set(self.0.get()+1);
        Some(Tick(1))
    }
    fn fit(''').replace('renderer.add(Shadow);','''let counter=Rc::new(Cell::new(0));
    renderer.add(Shadow(counter.clone()));''').replace(
    '        renderer.frame_lit_scheduled', '''        assert!(renderer.wants_frame(&sim,&view));
        renderer.frame_lit_scheduled''').replace('    println!(','''    assert_eq!(counter.get(),1011);
    println!(''')


def payload(stock):
    # Use the original game's setup. Benchmark full producer sync, including
    # a run and a singleton for each gap. Do not time a caught panic.
    text=(stock/'game/render-core/tests/unit/payload_runs.rs').read_text()
    scene=text[text.index('use exact_game_core::*;'):text.index('impl Producer for Probe')]
    return 'use exact_game_render_core::*;\n'+scene+"""
use std::hint::black_box;
use std::time::Instant;
impl Producer for Probe {
    fn register(&mut self,r:&mut Registrar<'_>){
        r.name("payload run probe");
        r.look::<Mark>();
        r.payload(4);
        r.pipeline(Pipeline::new(Role::DepthOnly,"unused",&[]));
    }
    fn sync(&mut self,c:&Changes<'_>,out:&mut Records<'_>){
        for _ in c.of::<Mark>(){
            let mut holes=Vec::with_capacity(self.0);
            let mut separators=Vec::with_capacity(self.0);
            let mut high=0;
            for i in 0..self.0 {
                let n=(i%4+1) as u32;
                let run=out.payloads(n);
                assert_eq!(run.index(),high);
                holes.push(run);
                high+=n;
                let id=out.payload(&[self.1;4]);
                assert_eq!(id.index(),high);
                separators.push(id);
                high+=1;
            }
            for id in holes.drain(..){out.free_payload(id)}
            for i in 0..self.0 {
                let run=out.payloads((i%4+1) as u32);
                out.payload_at(run,0,&[self.1;4]);
                holes.push(run);
            }
            for id in holes.into_iter().chain(separators){out.free_payload(id)}
            let all=out.payloads(high);
            assert_eq!(all.index(),0);
            out.free_payload(all);
            *self.2.borrow_mut()=Ok(());
        }
    }
    fn draw(&self,_:Role,_:&mut Pass<'_>){}
    fn report(&self,_:&ViewMath,_:&mut Reported<'_>){}
}
fn main(){
    let start=Instant::now();
    let mut count=0;
    for i in 0..64 {
        let result=Rc::new(RefCell::new(Err("no producer sync")));
        let mut r=Renderer::new(exact_gpu_device::Capabilities::default(),1,1);
        r.add(Probe(128,black_box(i),result.clone()));
        let mut sim=Sim::new::<Scene>((),1,Identity::default()).unwrap();
        r.advance(&mut sim,&mut [],0,&Settings::default());
        (*result.borrow()).unwrap();
        count+=1;
    }
    println!("{} {count} {} {}",start.elapsed().as_nanos(),count*385,count*448);
}
"""


def device():
    return """use exact_gpu_device::{Capabilities,Format};
use exact_game_render_core::Renderer;
use std::{hint::black_box,time::Instant};
fn main(){
    let mut renderer=Renderer::new(Capabilities::default(),1,1);
    let mut sum=0u64;
    let start=Instant::now();
    for i in 2..=2049 {
        let format=if i%2==0 {Format::Bgra8Unorm} else {Format::Rgba8Unorm};
        renderer.rebuild_for(black_box(i),format).unwrap();
        assert_eq!(renderer.target_format(),format);
        renderer.rebuild(i-1);
        let refusal=renderer.rebuild_for(i,format).unwrap_err();
        sum+=refusal.len() as u64;
        assert_eq!(renderer.target_format(),format);
    }
    println!("{} {sum} 2048 2048",start.elapsed().as_nanos());
}
"""


def zero(stock):
    # Use a single marked entity and the fixture's actual TwoBand producer.
    tests=stock/'game/render-core/tests'
    fixture=(tests/'zero_base.rs').read_text()
    common=(tests/'common/mod.rs').read_text()
    stage=(tests/'unit/payload_runs.rs').read_text()
    body=fixture[fixture.index('struct TwoBand'):fixture.index('fn render_once')]
    scene=stage[stage.index('#[derive(Clone, Debug, PartialEq)]'):stage.index('impl Producer for Probe')]
    view='fn view(_: &Read, _: &mut ViewTick) {}'
    assert scene.count(view)==1
    scene=scene.replace(view,'''fn view(_: &Read, v: &mut ViewTick) {
        v.camera(Camera::new(math::Pose::IDENTITY,Lens::orthographic(64.0)));
    }''')
    quad=common[common.index('pub const QUAD:'):common.index('impl Producer for Rings')]
    return """
use exact_game_render_core::*;
use exact_game_core::*;
use exact_gpu_device::{Capabilities,Command,Handle,PresentTarget,SurfaceId,VertexFormat,encode};
use std::{hint::black_box,time::Instant};
""" + scene + quad + body.replace('::<Ring>', '::<Mark>') + """
fn main(){
    let mut sim=Sim::new::<Scene>((),1,Identity::default()).unwrap();
    let mut view=View::new(ViewId(0),Size{width:64.0,height:64.0},1.0);
    let mut renderer=Renderer::new(Capabilities::default(),1,1);
    renderer.set_zero_base_instance(true);
    renderer.add(TwoBand{batch_a:None,batch_b:None});
    renderer.advance(&mut sim,&mut [&mut view],0,&Settings::default());
    let mut render=|| renderer.frame(&sim,&view,0.0,PresentTarget::Surface{
        surface:SurfaceId(1),texture:Handle::new(1,1),
    });
    let mut hash=14695981039346656037u64;
    let mut bytes=0;
    for _ in 0..11 {
        let frame=render();
        let mut draws=0;
        for command in &frame.commands {
            if let Command::Draw(_,s)|Command::DrawIndexed(_,_,s)=command {
                assert_eq!(s.start,0);
                assert!(s.end>0);
                draws+=1;
            }
        }
        assert!(draws>=2);
        let packet=encode(&frame);
        bytes+=packet.len();
        hash=packet.iter().fold(hash,|h,b|(h ^ u64::from(*b)).wrapping_mul(1099511628211));
    }
    let start=Instant::now();
    let mut sum=0;
    for _ in 0..1000 {
        let f=black_box(render());
        sum+=f.commands.len()+f.bytes.len();
    }
    println!("{} {hash} {sum} {bytes}",start.elapsed().as_nanos());
}
"""


def buffers(stock):
    fixture=(stock/'game/render-core/tests/frame_buffers.rs').read_text()
    scene=fixture[:fixture.index('fn check(fault:')]
    # Exercise both reading APIs. The cache belongs to the producer and
    # crosses views. The same comparison runs in optimized Rust and K.
    scene=scene.replace('struct Probe {','struct Probe {\n    cache: FramePosePair,')
    read='self.reading.borrow_mut().pair = out.pair(None, self.owner.as_ref().unwrap(), 0);'
    assert scene.count(read)==1
    scene=scene.replace(read,read+'''
        let cached=out.retained_pair(None,self.owner.as_ref().unwrap(),0,&mut self.cache);
        assert_eq!(cached,self.reading.borrow().pair);''')
    start=fixture[fixture.index('    let mut sim ='):fixture.index('    let first = draw(')]
    start=start.replace('    let _ = fault;', '').replace('r.add(Probe {','r.add(Probe { cache: FramePosePair::default(),')
    return scene+'''
use std::{hint::black_box,time::Instant};
fn main() {
'''+start+'''
    let mut hash=14695981039346656037u64;
    let mut bytes=0;
    for i in 0..12 {
        let frame=draw(&mut r,if i%2==0{&a}else{&b},0.5);
        let pair=read.borrow().pair.unwrap();
        assert_eq!((pair.0.translation.x,pair.1.translation.x),(1.0,2.0));
        let packet=exact_gpu_device::encode(&frame);
        bytes+=packet.len();
        hash=packet.iter().fold(hash,|h,b|(h ^ u64::from(*b)).wrapping_mul(1099511628211));
    }
    let start=Instant::now();
    let mut sum=0;
    for i in 0..1000 {
        let f=black_box(draw(&mut r,if i%2==0{&a}else{&b},0.5));
        sum+=f.commands.len()+f.bytes.len();
    }
    println!("{} {hash} {sum} {bytes}",start.elapsed().as_nanos());
}
'''

def msaa(stock):
    s=zero(stock)
    old='renderer.set_zero_base_instance(true);'
    assert s.count(old)==1
    return s.replace(old,old+'\n    renderer.msaa(exact_gpu_device::SampleCount::Four);')

def named(stock):
    # Use the original Invert pass. Keep identical payloads in the
    # stock and overlay programs, including the warmed shader module.
    fixture=(stock/'game/render-core/tests/schedule2.rs').read_text()
    inv=fixture[fixture.index('#[derive(Default)]\nstruct Invert'):fixture.index('fn named_read(')]
    flat=next(line for line in fixture.splitlines() if line.startswith('const FLAT:'))
    s=zero(stock)
    s=s[:s.index('struct TwoBand')]+flat+'\n'+inv.replace('::<Ring>', '::<Mark>')+s[s.index('fn main(){'):]
    a=s.index('    let mut view=View::new')
    b=s.index('    let mut hash=',a)
    s=s[:a]+'''    let mut renderer=Renderer::new(Capabilities::default(),1,1);
    renderer.add(Invert::default());
    let mut views:Vec<_>=(0..64).map(|id|View::new(ViewId(id),Size{width:64.0,height:64.0},1.0)).collect();
    renderer.advance(&mut sim,&mut views.iter_mut().collect::<Vec<_>>(),0,&Settings::default());
    let passes=[
        ScheduledPass::color().target(PassTarget::Color("scene",[64,64])),
        ScheduledPass::color().named("view").reads(&["scene"]),
    ];
    let mut render=|id:usize|renderer.frame_scheduled(&sim,&views[id],1.0,PresentTarget::Surface{
        surface:SurfaceId(id as u32+1),texture:Handle::new(id as u32+1,1),
    },&passes);
''' +s[b:]
    a=s.index('    for _ in 0..11')
    b=s.index('        let packet=',a)
    s=s[:a]+'''    for i in 0..128 {
        let frame=render(i%64);
        assert!(frame.commands.iter().any(|c|matches!(c,Command::SetBindGroup(2,_))));
        assert!(frame.commands.iter().any(|c|matches!(c,Command::Draw(..))));
        if i>=64 {
            assert!(!frame.commands.iter().any(|c|matches!(c,Command::CreateBindGroup(..))));
        }
''' +s[b:]
    return s.replace('for _ in 0..1000 {\n        let f=black_box(render());',
                     'for i in 0..1000 {\n        let f=black_box(render(i%64));')

def lazy(stock):
    fixture=(stock/'game/render-core/tests/lazy_pipelines.rs').read_text()
    body=fixture[fixture.index('const FLAT:'):fixture.index('#[test]')]
    s=zero(stock)
    s=s[:s.index('struct TwoBand')]+body.replace('::<Ring>', '::<Mark>')+s[s.index('fn main(){'):]
    s=s.replace('renderer.set_zero_base_instance(true);','')
    s=s.replace('renderer.add(TwoBand{batch_a:None,batch_b:None});',
                'renderer.add(Waiting{unused:64,held:None});')
    s=s.replace('assert!(draws>=2);','assert_eq!(draws,1);')
    s=s.replace('    let mut render=|| renderer.frame(', '    let render=|renderer:&mut Renderer| renderer.frame(')
    s=s.replace('render()', 'render(&mut renderer)')
    return s.replace('    let start=Instant::now();','''    let first=renderer.pipeline_hints("waiting","preferred");
    assert_eq!(first.commands.len(),64);
    let packet=encode(&first);
    assert_eq!(packet,encode(&renderer.pipeline_hints("waiting","preferred")));
    hash=packet.iter().fold(hash,|h,b|(h ^ u64::from(*b)).wrapping_mul(1099511628211));
    let start=Instant::now();''')

def allocation(stock):
    # Two batches share a ten-level upload. Alternate surfaces, replacing
    # every backing image and rebuilding the device every eighth frame.
    s=zero(stock).replace('renderer.set_zero_base_instance(true);','')
    s=s.replace('r.name("zero_base_two_band");','''r.name("two_band_mips");
        r.mip_texture(6,[512,1],(0..10).map(|i|vec![i as u8;4*(512>>i)]).collect());''')
    return s[:s.index('    let mut render=')] + """
    let mut hash=14695981039346656037u64;
    let mut bytes=0;
    let mut sum=0;
    let start=Instant::now();
    for i in 0..512u32{
        let generation=1+i/8;
        if i!=0 && i%8==0{renderer.rebuild(generation);}
        let f=black_box(renderer.frame(&sim,&view,0.0,PresentTarget::Surface{
            surface:SurfaceId(1+i%4),texture:Handle::new(i+1,generation),
        }));
        sum+=f.commands.len()+f.bytes.len();
        if i<16 || i>=504{
            let n=f.commands.iter().filter(|c|matches!(c,Command::WriteTextureMip(..))).count();
            assert_eq!(n,if i%8==0{9}else{0});
            let packet=encode(&f);
            bytes+=packet.len();
            hash=packet.iter().fold(hash,|h,b|(h ^ u64::from(*b)).wrapping_mul(1099511628211));
        }
    }
    println!("{} {hash} {sum} {bytes}",start.elapsed().as_nanos());
}
"""


def hints(stock):
    scene=lazy(stock)
    start=scene.index('    let start=Instant::now();',scene.index('fn main(){'))
    return scene[:start]+"""
    let start=Instant::now();
    let mut sum=0;
    for i in 0..1024{
        let producer=black_box(if i%4==0{"absent!"}else{"waiting"});
        let preferred=black_box(if i%2==0{"vertex"}else{"preferred"});
        let f=black_box(renderer.pipeline_hints(producer,preferred));
        assert_eq!(f.commands.len(),if i%4==0{0}else{64});
        sum+=f.commands.len()+f.bytes.len();
        if i<8 || i>=1016{
            let packet=encode(&f);
            bytes+=packet.len();
            hash=packet.iter().fold(hash,|h,b|(h ^ u64::from(*b)).wrapping_mul(1099511628211));
        }
    }
    let elapsed=start.elapsed().as_nanos();
    assert_eq!(packet,encode(&renderer.pipeline_hints("waiting","preferred")));
    println!("{elapsed} {hash} {sum} {bytes}");
}
"""
