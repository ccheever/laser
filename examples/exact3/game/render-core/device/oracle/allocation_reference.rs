#[derive(Clone,Copy)]
struct Span{offset:u32,length:u32}
struct Rect{x:u32,y:u32,width:u32,height:u32}
enum Command{WriteTexture((),Rect,Span,u32,u32),WriteTextureMip((),Rect,Span,u32,u32,u32)}
struct Sink(Vec<u32>);
impl Sink{
    fn push(&mut self,c:Command){
        let (r,b,p,l)=match c{
            Command::WriteTexture((),r,b,p,0)=>(r,b,p,0),
            Command::WriteTextureMip((),r,b,p,0,l)=>(r,b,p,l),
            _=>panic!()
        };
        assert_eq!((r.x,r.y),(0,0));
        self.0.extend([r.width,r.height,b.offset,b.length,p,l]);
    }
}
struct Base{capacity:(u32,u32)}
mod poses{include!(concat!(env!("OUT_DIR"),"/pose_stride.rs"));}
include!(concat!(env!("OUT_DIR"),"/allocation_body.rs"));
pub fn trace(i:u32)->Vec<u32>{
    let width=1+(i*13)%31;
    let height=1+(i*17)%43;
    let levels=if i%2==0{1}else{32-width.max(height).leading_zeros()};
    let bytes=Span{offset:9*i,length:16384};
    let base=Base{capacity:((i%5)*64,((i/3)%4)*128)};
    let mut w=Sink(vec![width,height,levels,bytes.offset,bytes.length,i%2,base.capacity.0,base.capacity.1,
        (i/2)%2,poses::POSE_BYTES as u32]);
    w.0.extend(growth(base,i*2,i*3,((i/2)%2==1).then_some(())));
    if i%2==0{upload::<false>(width,height,levels,bytes,&mut w)}
    else{upload::<true>(width,height,levels,bytes,&mut w)}
    w.0
}
