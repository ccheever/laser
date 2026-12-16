// The original draw, texture and pipeline methods execute against
// recording SDK objects. No draw computations run in this harness.
#![allow(non_snake_case, non_upper_case_globals, dead_code, unused_unsafe)]
use std::{cell::Cell, ops::Range};
type ProtocolObject<T> = T;
type Obj<T> = Box<T>;
type MTLPrimitiveType = ();
trait MTLBuffer {
    fn id(&self) -> usize;
}
impl MTLBuffer for Obj<dyn MTLBuffer> {
    fn id(&self) -> usize { (**self).id() }
}
impl MTLBuffer for usize {
    fn id(&self) -> usize {
        *self
    }
}
#[derive(Clone, Copy)]
enum IndexFormat {
    Uint16,
    Uint32,
}
enum MTLIndexType {
    UInt16,
    UInt32,
}
struct Handle {
    index: u32,
}
enum Command {
    Draw(Range<u32>, Range<u32>),
    DrawIndexed(Range<u32>, i32, Range<u32>),
    DrawIndirect(Handle, u64),
    DrawIndexedIndirect(Handle, u64),
    Other,
}
struct Resources(Obj<dyn MTLBuffer>);
impl Resources {
    fn buffer(&self, _: u32) -> &Obj<dyn MTLBuffer> {
        &self.0
    }
}
struct Encoder(Cell<Option<(usize, usize, usize, bool)>>);
impl Encoder {
    fn log(&self, start: usize, n: usize, m: usize, base: bool) {
        assert!(self.0.replace(Some((start, n, m, base))).is_none())
    }
    fn drawPrimitives_vertexStart_vertexCount_instanceCount(
        &self,
        _: (),
        v: usize,
        n: usize,
        m: usize,
    ) {
        self.log(v, n, m, false)
    }
    fn drawPrimitives_vertexStart_vertexCount_instanceCount_baseInstance(
        &self,
        _: (),
        v: usize,
        n: usize,
        m: usize,
        _: usize,
    ) {
        self.log(v, n, m, true)
    }
    fn drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount(
        &self,
        _: (),
        n: usize,
        _: MTLIndexType,
        _: &dyn MTLBuffer,
        o: usize,
        m: usize,
    ) {
        self.log(o, n, m, false)
    }
    fn drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount_baseVertex_baseInstance(
        &self,
        _: (),
        n: usize,
        _: MTLIndexType,
        _: &dyn MTLBuffer,
        o: usize,
        m: usize,
        _: isize,
        _: usize,
    ) {
        self.log(o, n, m, true)
    }
    fn drawPrimitives_indirectBuffer_indirectBufferOffset(
        &self,
        _: (),
        b: &dyn MTLBuffer,
        o: usize,
    ) {
        self.log(o, b.id(), 0, false)
    }
    fn drawIndexedPrimitives_indexType_indexBuffer_indexBufferOffset_indirectBuffer_indirectBufferOffset(
        &self,
        _: (),
        _: MTLIndexType,
        _: &dyn MTLBuffer,
        _: usize,
        b: &dyn MTLBuffer,
        o: usize,
    ) {
        self.log(o, b.id(), 0, false)
    }
}
#[derive(Clone, Copy, PartialEq)]
enum SampleCount {
    One,
    Four,
}
fn samples(s: SampleCount) -> usize {
    if s == SampleCount::One { 1 } else { 4 }
}
fn pixel_format(_: u8) -> u8 {
    0
}
struct Size {
    width: u32,
    height: u32,
}
struct TextureDesc {
    format: u8,
    layers: u32,
    samples: SampleCount,
    usage: TextureUsage,
    size: Size,
}
struct TextureUsage(u8);
impl TextureUsage {
    const TEXTURE_BINDING: u8 = 1;
    const STORAGE_BINDING: u8 = 2;
    const RENDER_ATTACHMENT: u8 = 4;
    const TRANSIENT: u8 = 8;
    fn contains(&self, n: u8) -> bool {
        self.0 & n != 0
    }
}
enum MTLTextureType {
    Type2D,
    Type2DArray,
    Type2DMultisample,
}
enum MTLStorageMode {
    Private,
    Memoryless,
}
struct MTLTextureUsage;
impl MTLTextureUsage {
    fn empty() -> u8 {
        0
    }
    const ShaderRead: u8 = 1;
    const ShaderWrite: u8 = 2;
    const RenderTarget: u8 = 4;
}
#[derive(Default)]
struct Descriptor {
    kind: Cell<u8>,
    length: Cell<usize>,
    usage: Cell<u8>,
    mode: Cell<u8>,
}
fn texture_descriptor() -> Result<Descriptor, ()> {
    Ok(Descriptor::default())
}
impl Descriptor {
    fn setTextureType(&self, n: MTLTextureType) {
        self.kind.set(n as u8)
    }
    fn setArrayLength(&self, n: usize) {
        self.length.set(n)
    }
    fn setUsage(&self, n: u8) {
        self.usage.set(n)
    }
    fn setStorageMode(&self, n: MTLStorageMode) {
        self.mode.set(n as u8)
    }
    fn setPixelFormat(&self, _: u8) {}
    fn setWidth(&self, _: usize) {}
    fn setHeight(&self, _: usize) {}
    fn setMipmapLevelCount(&self, _: usize) {}
    fn setSampleCount(&self, _: usize) {}
}
trait MTLTexture {}
trait MTLComputePipelineState {}
impl MTLComputePipelineState for () {}
thread_local! {
    static FAIL:Cell<usize>=const{Cell::new(5)};
    static COUNT:Cell<usize>=const{Cell::new(0)};
}
fn fail(i: usize) -> bool {
    assert_eq!(i, COUNT.replace(i + 1));
    i == FAIL.get()
}
mod dispatch2 {
    pub struct DispatchData;
    impl DispatchData {
        pub fn from_bytes(_: &[u8]) -> Self {
            Self
        }
    }
}
struct Library;
impl Library {
    fn newFunctionWithName(&self, _: &()) -> Option<()> {
        (!fail(2)).then_some(())
    }
}
fn shader_name(_: &str) -> Result<(), &'static str> {
    if fail(1) { Err("name") } else { Ok(()) }
}
fn error_text(_: Option<&()>) -> String {
    "library".into()
}
fn compute_pipeline(_: &dyn MTLDevice, _: &()) -> Result<Obj<dyn MTLComputePipelineState>, String> {
    if fail(3) {
        Err("compile".into())
    } else {
        Ok(Box::new(()))
    }
}
trait MTLDevice {
    fn newTextureWithDescriptor(&self, t: &Descriptor) -> Option<Obj<dyn MTLTexture>>;
    fn newLibraryWithData_error(&self, _: &dispatch2::DispatchData) -> Result<Library, Box<()>> {
        if fail(0) { Err(Box::new(())) } else { Ok(Library) }
    }
}
struct Device(Cell<(u8, usize, u8)>);
impl MTLDevice for Device {
    fn newTextureWithDescriptor(&self, t: &Descriptor) -> Option<Obj<dyn MTLTexture>> {
        self.0.set((
            t.kind.get(),
            t.length.get(),
            t.usage.get() + 8 * t.mode.get(),
        ));
        None
    }
}
#[path = "reference_draw.rs"]
mod reference;
fn main() {
    let resources = Resources(Box::new(1usize));
    let enc = Encoder(Cell::new(None));
    for (indexed, wide, base) in [
        (false, false, 0),
        (true, false, 0),
        (true, true, 0),
        (true, false, -2),
        (true, true, 1),
    ] {
        let fmt = if wide {
            IndexFormat::Uint32
        } else {
            IndexFormat::Uint16
        };
        for (start, stop) in [(0, 0), (0, 4), (2, 2), (2, 7), (15, u32::MAX)] {
            for (first, end, origin) in [
                (0, 0, 33),
                (0, 4, 48),
                (5, 12, 8),
                (7, 7, usize::MAX),
                (u32::MAX - 1, u32::MAX, 12),
                (u32::MAX, 0, 26),
            ] {
                if first > end && (!indexed || start != stop) {
                    continue;
                }
                let cmd = if indexed {
                    Command::DrawIndexed(first..end, base, start..stop)
                } else {
                    Command::Draw(first..end, start..stop)
                };
                reference::draw(
                    &enc,
                    (),
                    &cmd,
                    Some((&9usize, fmt, origin)),
                    None,
                    &resources,
                );
                let (o, n, m, b) = enc.0.take().unwrap();
                println!(
                    "draw {} {} {} {first} {end} {start} {stop} {origin} {o} {n} {m} {}",
                    indexed as u8,
                    wide as u8,
                    (base != 0) as u8,
                    b as u8
                );
            }
        }
    }
    for indexed in [false, true] {
        for available in [false, true] {
            let h = Handle { index: 0 };
            let cmd = if indexed {
                Command::DrawIndexedIndirect(h, 32)
            } else {
                Command::DrawIndirect(h, 32)
            };
            reference::draw(
                &enc,
                (),
                &cmd,
                Some((&9usize, IndexFormat::Uint32, 8)),
                available.then_some((&2usize, 96)),
                &resources,
            );
            let (offset, id, _, _) = enc.0.take().unwrap();
            assert!(matches!((offset, id), (32, 1) | (96, 2)));
            println!("clamped {} {} {}", indexed as u8, available as u8, id - 1);
        }
    }
    let device = Device(Cell::default());
    for layers in [0, 1, 2, u32::MAX] {
        for multi in [false, true] {
            for bits in 0..16 {
                let samples = if multi {
                    SampleCount::Four
                } else {
                    SampleCount::One
                };
                let d = TextureDesc {
                    format: 0,
                    layers,
                    samples,
                    usage: TextureUsage(bits),
                    size: Size {
                        width: 4,
                        height: 4,
                    },
                };
                reference::texture(&device, &d, 1);
                let (kind, len, usage) = device.0.get();
                println!(
                    "texture {layers} {} {bits} {kind} {len} {usage}",
                    multi as u8
                );
            }
        }
    }
    for fail in 0..5 {
        FAIL.set(fail);
        COUNT.set(0);
        let code = match reference::load_clamp_pipeline(&device, &[], "kernel").as_deref() {
            Ok(_) => 4,
            Err(e) => match e.as_str() {
                "Metal indirect clamp library: library" => 5,
                "name" => 6,
                "missing indirect clamp function in Metal library" => 7,
                "compile" => 8,
                _ => unreachable!(),
            },
        };
        println!("clamp {fail} {} {code}", COUNT.get());
    }
}
