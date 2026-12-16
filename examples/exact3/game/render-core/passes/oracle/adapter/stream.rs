// The two storage ids are relative to this exclusive frame loan.
// K advances the prefixes. Rust supplies the actual typed command.
fn pixel_fill(w: &mut Writer, operation: u32, data: &[u8]) -> (exact_gpu_device::ByteRange, bool) {
    let mut row = k::RcWriter {
        bytes: 0,
        length: w.bytes.len().try_into().expect("a frame's bytes fit 4 GiB"),
        commands: 0,
        count: w.commands.len().try_into().unwrap(),
        written: w.written,
    };
    let start = w.bytes.len();
    let end = start.checked_add(data.len()).unwrap();
    w.bytes.resize(end, 0);
    let offset = k::rc_pixel_fill(&mut row, u32::MAX, operation, data, &mut w.bytes).unwrap();
    if offset > u64::from(u32::MAX) {
        w.bytes.truncate(start);
        panic!("pixel writer reservation failed");
    }
    w.written = row.written;
    (
        exact_gpu_device::ByteRange {
            offset: offset as u32,
            length: row.length - start as u32,
        },
        row.count as usize > w.commands.len(),
    )
}

fn pixel_push(w: &mut Writer, command: Command) {
    assert!(pixel_fill(w, 0, &[]).1);
    w.commands.push(command);
}

fn pixel_arena(w: &mut Writer, data: &[u8]) -> exact_gpu_device::ByteRange {
    pixel_fill(w, 1, data).0
}

fn pixel_write(w: &mut Writer, buffer: Handle<Buffer>, offset: u64, data: &[u8]) {
    let (bytes, emit) = pixel_fill(w, 2, data);
    if emit {
        w.commands.push(Command::WriteBuffer {
            buffer,
            offset,
            bytes,
        });
    }
}
