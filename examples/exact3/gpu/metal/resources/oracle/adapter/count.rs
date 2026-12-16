fn count_indexed_indirect(commands: &[Command]) -> gm_resource_flight::GmResourceScan {
    let mut tags = [0; 256];
    let mut scan = gm_resource_flight::GmResourceScan::default();
    for chunk in commands.chunks(tags.len()) {
        for (tag, cmd) in tags.iter_mut().zip(chunk) {
            *tag = match cmd {
                Command::SetIndexBuffer(..) => 16,
                Command::DrawIndexedIndirect(..) => 22,
                _ => 0,
            };
        }
        gm_resource_flight::gm_flight_scan(&mut scan, &tags[..chunk.len()]).unwrap();
    }
    scan
}

// Execute a single overflow only after K has signalled the exact boundary.
// This follows rustc overflow-checks independently of debug assertions.
#[inline(never)]
fn overflow_boundary() {
    let _ = std::hint::black_box(u32::MAX) + 1;
}
