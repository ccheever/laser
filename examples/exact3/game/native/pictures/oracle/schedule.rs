// The original Trace selects faults. This recording device always
// reports Shown and records the last request without opening Vulkan.
const SIZE:[u32;2]=[8,6];
#[derive(PartialEq)]
enum Presented{Shown}
#[repr(u32)]
enum Fault{CreateSurfaceLost=1,AttachLost,CreateChainLost,AcquireLost,PresentLost,AttachTimeout}
struct VulkanDevice(u32);
impl VulkanDevice{
    fn test_window_fault(&mut self,f:Fault){self.0=f as u32;}
    fn acquire(&self)->Result<Presented,String>{Ok(Presented::Shown)}
}
type VulkanScreen=VulkanDevice;
struct Gpu<T>{device:T}
impl Gpu<VulkanDevice>{
    fn device(&mut self)->&mut Self{self}
    fn acquire(&self)->Result<Presented,String>{self.device.acquire()}
    fn resize(&mut self,_:[u32;2])->Result<(),String>{Ok(())}
}
include!(env!("TINY_SCHEDULE"));
fn event(site:Site,during:During,limit:u32,losses:u32,attach:bool,shown:bool,interleaved:bool)->u32{
    let mut t=Trace::new(Case{site,during,losses:(limit!=0).then_some(limit as usize)});
    t.losses=losses as usize;
    t.interleaved=interleaved;
    let mut gpu=Gpu{device:VulkanDevice(0)};
    if attach {t.attach(1,&mut gpu.device);}
    else {
        t.attempts.push((1,0));
        t.shown_on_layer=shown;
        t.before_frame(&mut gpu).unwrap();
    }
    gpu.device.0
}
fn cases(diff:impl Fn(&[u8],&[u8],u32,u32)->[u32;10],
         fault:impl Fn(Site,During,u32,u32,bool,bool,bool)->u32){
    let mut seed=532u32;
    for i in 0..14 {
        let mut a=[0u8;64];
        let mut b=a;
        for j in 0..64 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            a[j]=seed as u8;
            b[j]=if i>4 && seed%5==0 {(seed>>15) as u8} else {a[j]};
        }
        if i==1 {b[29]^=1;}
        let (na,nb,w,h)=match i {2=>(63,64,8,2),3=>(64,64,7,2),4=>(0,0,0,0),_=>(64,64,8,2)};
        let value=diff(&a[..na],&b[..nb],w,h);
        let bytes=|v:&[u8]|v.iter().map(|x|format!("\\x{x:02x}")).collect::<String>();
        println!("pub fn test_rgba_{i}() -> bool:");
        println!("\tlet d=gnp_diff(a: b\"{}\",b: b\"{}\",w: {w},h: {h})",bytes(&a[..na]),bytes(&b[..nb]));
        println!("\tif d.valid!={}: return false",value[0]==1);
        for (field,word) in ["count","largest","left","top","right","bottom","first","ours","theirs"].into_iter().zip(&value[1..]){
            println!("\tif d.{field}!={word}: return false");
        }
        println!("\treturn true");
    }
    for (s,site) in [Surface,Support,Chain,FirstAcquire,FirstPresent,LaterAcquire,LaterPresent,Resize].into_iter().enumerate(){
        println!("pub fn test_schedule_{s}() -> bool:");
        let mut v=Vec::new();
        for (d,during) in [Plain,DeviceLoss,Close,Screenshot,SizeEvent].into_iter().enumerate(){
            for limit in 0..=6 {
                for losses in 0..=7 {
                    for phase in 0..4 {
                        let answer=fault(site,during,limit,losses,phase<2,phase==3,phase==1);
                        v.push(format!("\\x{answer:02x}"));
                    }
                }
            }
            assert!(d<5);
        }
        println!("\tlet expected=b\"{}\"",v.join(""));
        println!("\tvar i: u32=0\n\tfor d in 0..<5:\n\t\tfor limit in 0..<7:\n\t\t\tfor losses in 0..<8:\n\t\t\t\tfor phase in 0..<4:");
        println!("\t\t\t\t\tlet f=gnp_fault(site: {s},during: d,limit:,losses:,attach: phase<2,shown: phase==3,interleaved: phase==1)");
        println!("\t\t\t\t\tif f!=as_u32(expected[i]): return false\n\t\t\t\t\ti+=1\n\treturn true");
    }
}
