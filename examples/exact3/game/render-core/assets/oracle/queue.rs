// Only the handles, producer and sink are test doubles. The Rust module
// supplies both rewrite_layers and write_layers, including queue retirement.
struct Gpu {
    writes: Vec<LayerWrite>,
    bound: u32,
    layer_bytes: u64,
    still: bool,
}
enum RenderFault { RebuildWholeRows, LayerWriteWhole, LayerRowFirst, LayerEpochStill, LayerQueueShrinks }
impl Gpu {
    fn fault(&self, f: RenderFault) -> bool { self.still && matches!(f,RenderFault::LayerEpochStill) }
    fn array(&self, w: &LayerWrite, _: &Registered) -> u32 { w.array }
}
struct ByteRange {offset:u32,length:u32}
enum Command {
    WriteTexture(u32, Rect, ByteRange, u32, u32),
    WriteTextureMip(u32, Rect, ByteRange, u32, u32, u32),
}
#[derive(Default)]
struct Writer {bytes:Vec<u8>,written:u64,commands:Vec<Command>}
impl Writer { fn push(&mut self, c:Command){ self.commands.push(c); } }
struct Array { name:&'static str, binding:u32, size:[u32;2], levels:u32, layers:u32, format:Format }
struct Registered { arrays:Vec<Array> }
struct Source(Vec<u8>);
impl Source { fn layer(&mut self, _:u32, _:u32)->&mut [u8]{ &mut self.0 } }
struct Slot {registered:Registered,producer:Source}
struct Renderer {slots:Vec<Slot>, gpu:Gpu, epoch:u64}

pub fn traces() {
    for (size, layers, levels, bound, format) in [
        ([4,4],2,3,16,Format::Rgba8UnormSrgb),
        ([5,3],1,3,8,Format::Rgba8Unorm),
        ([13,11],2,2,32,Format::Bc7RgbaUnorm),
        ([1,8],1,2,5,Format::R8Unorm),
        ([2,1],1,1,24,Format::Rgba8Unorm),
    ] {
        for still in [false,true] {
            let a=Array {name:"pool",binding:0,size,layers,levels,format};
            let mut r=Renderer {epoch:7, slots:vec![Slot{
                registered:Registered {arrays:vec![a]},producer:Source(vec![1;1024])}],
                gpu:Gpu {bound,writes:vec![],layer_bytes:0,still}};
            rewrite_layers::<true>(&mut r.gpu,&r.slots);
            let mut data=vec![size[0],size[1],layers,levels,bound,format as u32,still as u32,r.gpu.writes.len() as u32];
            for w in &r.gpu.writes {
                data.extend([w.slot,w.array,w.layer,w.mip]);
                data.extend(w.rect);
                data.push(w.row);
            }
            while !r.gpu.writes.is_empty() {
                let mut w=Writer::default();
                write_layers::<true>(&mut r,&mut w);
                assert!(!w.commands.is_empty());
                data.extend([w.commands.len() as u32,w.written as u32,w.bytes.len() as u32,r.epoch as u32,r.gpu.writes.len() as u32]);
                data.push(r.gpu.writes.first().map_or(0,|w|w.row));
            }
            row("queue",data);
        }
    }
}
