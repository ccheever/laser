// A recording sink for the pinned ZeroBase implementation. All resource
// types, including the command and the binding resource, are the real ones.
use exact_gpu_device::{BindGroup, BindGroupLayout, Binding, BindingResource, Buffer, BufferUsage,
    Command, Handle, Kind};
use super::{Plan, Batch};

mod poses { include!(concat!(env!("OUT_DIR"),"/pose_stride.rs")); }
mod records { include!(concat!(env!("OUT_DIR"),"/record_stride.rs")); }
struct Slot { store: Store }
struct Store { order: Order }
struct Order(Vec<u8>);
impl Order {
    fn bytes(&self, first: u32, end: u32) -> &[u8] {
        &self.0[4*first as usize..4*end as usize]
    }
}
#[derive(Default)]
struct Writer {
    commands: Vec<Command>,
    retired: Vec<u32>,
    data: Vec<u8>,
    scratch: u32,
    capacity: u64,
}
impl Writer {
    fn write(&mut self, buffer: Handle<Buffer>, offset: u64, data: &[u8]) {
        assert_eq!(offset,0);
        self.scratch = buffer.index;
        self.data.extend_from_slice(data);
    }
    fn push(&mut self, c: Command) { self.commands.push(c); }
    fn destroy<T>(&mut self, _: Kind, handle: Handle<T>) { self.retired.push(handle.index); }
}
struct Base {
    layout: Handle<BindGroupLayout>,
    pose: Option<[Handle<Buffer>;2]>,
    capacity: (u32,u32),
    globals: Handle<Buffer>,
}
struct Made { buffers: [Option<(Handle<Buffer>,u32)>;1] }
struct Gpu {
    zero_base: pinned::ZeroBase,
    next: u32,
    base: Option<Base>,
    globals_bytes: u64,
    made: Vec<Made>,
}
impl Gpu {
    fn handle<T>(&mut self) -> Handle<T> {
        let next=self.next;
        self.next+=1;
        Handle::new(next,3)
    }
    fn buffer(&mut self, w:&mut Writer, size:u64, _:BufferUsage) -> Handle<Buffer> {
        w.capacity=size;
        self.handle()
    }
}
mod pinned {
    use super::*;
    include!(concat!(env!("OUT_DIR"),"/zero_body.rs"));
}

pub(super) fn trace(n:u32,now:usize)->Vec<u32>{
    let mut gpu=Gpu{
        zero_base:pinned::ZeroBase::for_target(),next:1048576,
        base:Some(Base{
            layout:Handle::new(9,3),globals:Handle::new(10,3),
            pose:Some([Handle::new(11,3),Handle::new(12,3)]),capacity:(7,2)
        }),
        globals_bytes:336,made:vec![Made{buffers:[Some((Handle::new(13,3),9))]}]
    };
    let slots=[Slot{store:Store{order:Order((0..512).map(|i|i as u8).collect())}}];
    let mut out=vec![n,now as u32];
    gpu.zero_base.set_enabled(true);
    // A first allocation, a repeat, a growth or reuse and a final drain.
    for end in [2,2,n+1] {
        let mut w=Writer::default();
        let planned=vec![vec![Plan{producer:0,batches:vec![Batch{
            spans:vec![(0,1),(1,end),(1,end),(end,end)]
        }]}]];
        let prepare=gpu.zero_base.prepare.unwrap();
        prepare(&mut gpu,&mut w,&slots,&planned,now);
        assert_eq!(w.commands.len(),1);
        out.extend([w.retired.len() as u32,*w.retired.first().unwrap_or(&0),
                    *w.retired.get(1).unwrap_or(&0),w.scratch,w.capacity as u32]);
        let found=gpu.zero_base.find(0,1,end).unwrap();
        let Command::CreateBindGroup(h,layout,bindings)=&w.commands[0] else {panic!()};
        assert_eq!((h.index,h.generation,layout.index),(found.index,3,9));
        assert_eq!(bindings.len(),5);
        out.push(found.index);
        for (i,b) in bindings.iter().enumerate(){
            let BindingResource::Buffer(handle,offset,length)=b.resource else {panic!()};
            assert_eq!((b.binding,handle.generation),(i as u32,3));
            out.extend([handle.index,offset as u32,length as u32]);
        }
        out.push(w.data.len() as u32);
        out.extend(w.data.chunks_exact(4).map(|word|u32::from_le_bytes(word.try_into().unwrap())));
    }
    gpu.zero_base.set_enabled(false);
    assert!(gpu.zero_base.find(0,1,n+1).is_none() && gpu.zero_base.has_groups());
    let mut w=Writer::default();
    gpu.zero_base.release_groups(&mut w);
    assert!(!gpu.zero_base.has_groups());
    assert_eq!(w.retired.len(),1);
    out.push(w.retired[0]);
    out
}
