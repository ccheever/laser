
// The audit's unknown-name case, plus reverse order to exercise the heap.
// Exclude fixture construction and allocation of the caller's row buffer.
#[test]
fn cd_generated_image_scale() {
    use std::{hint::black_box,time::Instant};
    let b=exact_plan::builder::PlanBuilder::default();
    let value=Value::Number(1.).to_bytes();
    for n in [4000usize,9500] {
        for reverse in [false,true] {
            let mut image=b"EXKP\x01\x00".to_vec();
            image.extend((n as u16).to_le_bytes());
            for i in 0..n {
                let j=if reverse {n-1-i} else {i};
                image.extend(8u16.to_le_bytes());
                image.extend(format!("n{j:07}").as_bytes());
                image.extend([0;32]);
                image.extend((value.len() as u32).to_le_bytes());
                image.extend(&value);
            }
            assert_eq!(image.len(),8+n*55);
            let mut rows=vec![0;n*5];
            let rust=|| {
                let t=Instant::now();
                // One early Rust refusal can take less than one clock tick.
                for _ in 0..256 {
                    let result=kept::KeptImage::decode_for_account(b.plan(),black_box(&image),None);
                    assert!(black_box(result).is_none());
                }
                t.elapsed().as_nanos()/256
            };
            let mut laser=|| {
                let t=Instant::now();
                let result=k::cd_decode_for_account(black_box(&image),&[],false,&[],&[],&[],&[],&mut rows).unwrap();
                let ns=t.elapsed().as_nanos();
                assert_eq!(result,u32::MAX);
                ns
            };
            for round in 0..10 {
                let (r,k)=if round%2==0 {(rust(),laser())} else {let k=laser();(rust(),k)};
                if round>0 {
                    println!("CD_IMAGE_SCALE {n} {} {} {round} {r} {k} {}",image.len(),u8::from(reverse),n*5*4);
                }
            }
        }
    }
}
