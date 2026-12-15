#[cfg(bench)]
use std::hint::black_box;
#[cfg(bench)]
use std::time::Instant;

#[cfg(linked)]
use exact_apple_inputs::entries::arm;
#[cfg(linked)]
use exact_engine_api::Deadline;
#[cfg(not(linked))]
include!("reference.rs");

#[cfg(bench)]
include!("abi/inputs.rs");

fn cases() -> Vec<(Option<Deadline>, f64)> {
    let d = |at_ms, tolerance_ms| Some(Deadline { at_ms, tolerance_ms, now_ms: 0. });
    let mut rows = vec![include!("fixture.rs")].into_iter().flatten().collect::<Vec<_>>();
    rows.extend([
        (d(5., 0.), 0.), (d(5., 0.), 6.), (d(10400., 0.), 10100.),
        (d(7., 0.), 7.), (d(-1., -1.), 1.), (d(10., 1.), 0.),
        (d(-0., 0.), 0.), (d(-0., -1.), 0.), (d(0., -0.), 0.), (d(0., f64::NAN), 1.),
        (d(f64::INFINITY, 1.), 0.), (d(0., 1.), f64::NAN),
        (d(1., -1.), f64::INFINITY), (d(f64::MAX, 1.), -f64::MAX),
    ]);
    let mut x = 0x51eeda12u32;
    let mut sample = || {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        (x as i32) as f64 / 8192.
    };
    for _ in 0..32 {
        rows.push((d(sample(), sample() / 20.), sample()));
    }
    rows
}

fn bits(x:f64)->u64 {
    if x.is_nan(){0x7ff8000000000000} else {x.to_bits()}
}

#[cfg(bench)]
fn bench() {
    let rows=cases();
    for round in 0..9 {
        let mut ns=[0;2];
        let mut hashes=[0u64;2];
        for i in 0..2 {
            let k=(i+round)%2;
            let begin=Instant::now();
            for _ in 0..10000 {
                for &(d,now) in black_box(&rows) {
                    let mut result=[17,23];
                    let present=if k==0 {
                        arm(d,now).is_some_and(|(at,tol)| {
                            result=[at.to_bits(),tol.to_bits()];
                            true
                        })
                    } else {
                        ffi::ai_arm(d.is_some(),d.map_or(0.,|x|x.at_ms),
                            d.map_or(0.,|x|x.tolerance_ms),now,&mut result).unwrap()
                    };
                    hashes[k]=hashes[k].wrapping_mul(0x100000001b3)^black_box(bits(f64::from_bits(result[0]))^bits(f64::from_bits(result[1]))^(present as u64));
                }
            }
            ns[k]=begin.elapsed().as_nanos();
        }
        assert_eq!(hashes[0],hashes[1]);
        println!("{} {} {} {}", rows.len()*10000, ns[0],ns[1],hashes[0]);
    }
}

fn main() {
    #[cfg(bench)]
    bench();
    #[cfg(not(bench))]
    for (d, now) in cases() {
        let input=d.unwrap_or(Deadline{at_ms:0.,tolerance_ms:0.,now_ms:0.});
        let answer=arm(d,now);
        let (a,b)=answer.map_or((17,23),|(a,b)|(bits(a),bits(b)));
        println!("{} {} {} {} {} {} {}",d.is_some(),bits(input.at_ms),
            bits(input.tolerance_ms),bits(now),answer.is_some(),a,b);
    }
}
