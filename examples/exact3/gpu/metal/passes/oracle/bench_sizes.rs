
fn main() {
    use std::hint::black_box;
    let candidate = std::env::args().nth(1).as_deref() == Some("K");
    let mut lengths = [[0; 31]; 3];
    let mut valid = [false; 3];
    let mut stages = [Sizes::default(); 3];
    let mut uploads = 0u64;
    let mut checksum = 0u64;
    let mut seed = black_box(0x9659_ae1b_d451_ef17u64);
    let start = std::time::Instant::now();
    for frame in 0..8192 {
        for step in 0..16 {
            for i in 0..3 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let slot = ((seed >> 32) % 31) as u8;
                let previous = if candidate { stages[i].length(slot) } else { lengths[i][slot as usize] };
                let bytes = black_box(match step % 4 { 0 => 0, 1 => u64::MAX, 2 => previous, _ => seed });
                let available = (frame + i) % 4 != 0;
                let kind = ((seed >> 56) % (if i == 1 { 3 } else { 2 })) as u32;
                let (issued, value) = if candidate {
                    let stage = &mut stages[i];
                    if step == 0 { stage.pipeline(); }
                    if kind != 0 { stage.bind(slot, bytes); }
                    (available && stage.upload(), stage.length(slot))
                } else {
                    let stock = if i == 0 { stock_compute } else { stock_render };
                    let issued = stock(&mut lengths[i], &mut valid[i], step == 0, slot, bytes, kind, available);
                    (issued, lengths[i][slot as usize])
                };
                uploads += issued as u64;
                checksum = checksum.rotate_left(13) ^ value ^ (issued as u64);
            }
        }
    }
    println!("{} {} {} {}", 8192 * 16 * 3, uploads, checksum, start.elapsed().as_nanos());
}
