// R12 (WORKAROUNDS item 3): one frame past the size where the adapter's
// old word estimate passed u32::MAX (16 words a byte, about 268 MB). Built
// once against the stock crate and once against the adapted one; the two
// outputs must be equal. Not part of native.rs, which bypass.py reruns.
use exact_gpu_device::*;
fn main() {
    let n: u32 = 300_000_000;
    let h = Handle::new(1, 1);
    let usage = BufferUsage(BufferUsage::COPY_DST.0 | BufferUsage::UNIFORM.0);
    let mut table = ResourceTable::new(1, Capabilities(0));
    let create = Frame { commands: vec![Command::CreateBuffer(h, BufferDesc { size: n as u64, usage })], bytes: vec![] };
    table.commit(validate(&create, &table).unwrap());
    for (length, offset) in [(n, 0u64), (n, 4), (n - 4, 4)] {
        let f = Frame { commands: vec![Command::WriteBuffer { buffer: h, offset, bytes: ByteRange { offset: 0, length } }], bytes: vec![7; n as usize] };
        match validate(&f, &table) {
            Ok(c) => println!("{length} bytes at {offset}: accepted {c:?}"),
            Err(e) => println!("{length} bytes at {offset}: refused at {}: {}", e.command_index, e.reason),
        }
    }
}
