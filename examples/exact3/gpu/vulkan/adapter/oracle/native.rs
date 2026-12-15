#[path="../src/native_result.rs"] mod stock;
mod native_adapter;
use ash::vk;
use std::io::Write;
use stock::{Error,Point,SubmitError};

// Preserve opaque strings including NUL and non-ASCII bytes in the vectors.
fn hex(s:&[u8])->String { s.iter().map(|b|format!("{b:02x}")).collect() }

#[test]
fn all_native_results(){
    let mut vectors=std::fs::File::create(std::env::var_os("GV_NATIVE_VECTORS").unwrap()).unwrap();
    let mut check=|kind:u32,native:i32,a:u32,b:u32,detail:&str,lost:bool,answer:String|{
        let got=native_adapter::render(kind,native,a,b,detail.as_bytes());
        assert_eq!((got.0,got.1.as_slice()),(lost,answer.as_bytes()),"differential {kind} {native} {a} {b}");
        writeln!(vectors,"{kind}\t{native}\t{a}\t{b}\t{}\t{}\t{}.",hex(detail.as_bytes()),lost as u8,hex(answer.as_bytes())).unwrap()
    };
    for raw in RESULTS {
        let result=vk::Result::from_raw(*raw);
        let e=Error::from(result);
        check(2,*raw,0,0,"",e.lost(),e.reason());
        check(4,*raw,0,0,"",false,stock::failure(result));
        check(5,*raw,0,0,"",false,format!("{:?}",SubmitError::Before(result)));
        check(6,*raw,0,0,"",false,format!("{:?}",SubmitError::Queue(result)));
    }
    for turn in (0..512).chain([512,513,0x80000000,0x80000001,u32::MAX]){
        let e=Error::Transform(vk::SurfaceTransformFlagsKHR::from_raw(turn));
        check(1,-4,turn,0,"",e.lost(),e.reason());
    }
    for w in [0,1,42,u32::MAX] {
        for h in [0,2,4096,u32::MAX] {
            let e=Error::Extent(exact_gpu_device::Size{width:w,height:h});
            check(0,2,w,h,"",e.lost(),e.reason());
        }
    }
    for s in ["","refused\0\n", "カメラ 🪐", &"q".repeat(513)]{
        let e=Error::from(s.to_owned());
        check(3,-4,0,0,s,e.lost(),e.reason());
    }
    for (n,p) in POINTS.iter().enumerate(){
        check(7,0,n as u32,0,"",false,format!("{p:?}"));
    }
}
const RESULTS:&[i32]=&[i32::MIN,i32::MAX,-14,6,3456789,0,1,2,3,4,5,-1,-2,-3,-4,-5,-6,-7,-8,-9,-10,-11,-12,-13,-1000000000,-1000000001,1000001003,-1000001004,-1000003001,-1000011001,-1000012000,-1000023000,-1000023001,-1000023002,-1000023003,-1000023004,-1000023005,-1000158000,-1000174001,-1000255000,1000268000,1000268001,1000268002,1000268003,-1000299000,-1000338000,1000482000,-1000069000,-1000072003,-1000161000,-1000257000,1000297000];
const POINTS:&[Point]=&[
    Point::Reopen,
    Point::Headless,
    Point::CreateBuffer,
    Point::BindBuffer,
    Point::CreateImage,
    Point::BindImage,
    Point::ImageView,
    Point::Framebuffer,
    Point::Sampler,
    Point::PipelineLayout,
    Point::ShaderModule,
    Point::DescriptorPool,
    Point::DescriptorSetLayout,
    Point::DescriptorSet,
    Point::Pipeline,
    Point::RenderPass,
    Point::Binary,
    Point::Fence,
    Point::WaitWsi,
    Point::WaitAcquire,
    Point::WaitPresent,
    Point::WaitFront,
    Point::ResetWsi,
    Point::Support,
    Point::Capabilities,
    Point::Formats,
    Point::Modes,
    Point::CreateChain,
    Point::Images,
    Point::Acquire,
    Point::Present,
    Point::AllocateCommand,
    Point::ResetFence,
    Point::Allocate,
    Point::Begin,
    Point::End,
    Point::Submit,
    Point::Completed,
    Point::Wait,
    Point::Idle
];
