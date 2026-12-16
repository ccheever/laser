// One comparison at a time, borrowing already decoded rows on both arms.
use std::{hint::black_box, time::Instant};
mod k { include!("abi/appearance.rs"); }
include!("pixels.in");

fn main() {
    let linked = std::env::args().nth(1).unwrap()=="k";
    let mut frame=Pixels{width:64,height:64,channels:4,bytes:vec![0;64*64*4]};
    for px in frame.bytes.chunks_mut(8) { px[..3].copy_from_slice(&[21,63,106]); }
    let start=Instant::now();
    let mut hits=0;
    for i in 0..1_000_000 {
        let region=black_box(Region{x:i%32,y:1,w:20,h:16});
        let image=black_box(&frame);
        let answer=if linked {
            k::at_appearance_plain(&image.bytes,image.width as u32,image.height as u32,
                image.channels as u32,region.x as u32,region.y as u32,region.w as u32,region.h as u32).unwrap()==1
        } else { region.is_presented(image) };
        hits+=usize::from(answer);
    }
    let elapsed=start.elapsed().as_nanos();
    assert_eq!(hits,500000);
    println!("{elapsed} {hits}");
}
