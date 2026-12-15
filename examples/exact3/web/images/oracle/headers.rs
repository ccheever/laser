fn emit(data: &[u8]) {
    let (w,h) = decode(data).unwrap_or_default();
    for b in data {print!("{b:02x}");}
    println!("\t{w}\t{h}");
}

fn main() {
    seeded_tx_img_dims_decoders();
    for magic in [b"GIF87a", b"GIF89a", b"GIF88a"] {
        for (w,h) in [(0,1),(1,0),(1,1),(65535,65535)] {
            let b = minimal_gif(magic,w,h);
            for end in 0..=b.len() {emit(&b[..end]);}
        }
    }
}
