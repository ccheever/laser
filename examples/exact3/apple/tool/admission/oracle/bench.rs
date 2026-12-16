use std::hint::black_box;
use std::time::Instant;
use std::alloc::{GlobalAlloc,Layout,System};
use std::sync::atomic::{AtomicU64,Ordering::Relaxed};
struct Count;
static BYTES: AtomicU64=AtomicU64::new(0);
static CALLS: AtomicU64=AtomicU64::new(0);
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, layout:Layout)->*mut u8{
        BYTES.fetch_add(layout.size() as u64,Relaxed);
        CALLS.fetch_add(1,Relaxed);
        unsafe{System.alloc(layout)}
    }
    unsafe fn dealloc(&self,p:*mut u8,layout:Layout){unsafe{System.dealloc(p,layout)}}
}
#[global_allocator]
static ALLOC:Count=Count;
mod k {include!("abi/admission.rs");}
include!("reference.rs");
include!("inputs.rs");
include!("guidance_parts.rs");
fn laser(s:&str)->(Option<String>,Option<String>){
    guidance_parts(s,16*1024*1024)
}
fn run(k:bool)->(u128,u64,u64){
    let before=BYTES.load(Relaxed);
    let calls=CALLS.load(Relaxed);
    let t=Instant::now();
    for _ in 0..2000 {
        for &s in INPUTS{
            black_box(if k{laser(black_box(s))}else{format_refusal_guidance(black_box(s))});
        }
    }
    (t.elapsed().as_nanos(),BYTES.load(Relaxed)-before,CALLS.load(Relaxed)-calls)
}
fn main(){
    let mut seed=4217u32;
    let mut buf=Vec::new();
    let mut compared=0;
    let mut invalid=0;
    let limit=std::env::args().nth(1).map_or(1_000_000,|x|x.parse().unwrap());
    for i in 0..limit {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let n=(seed%240) as usize;
        buf.clear();
        for j in 0..n {buf.push((seed.rotate_left(j as u32)%128) as u8)}
        if seed&1!=0 {buf.extend_from_slice("λ\r\n\0🦀".as_bytes())}
        let word=INPUTS[seed as usize%INPUTS.len()];
        let cut=if seed&32==0 {word.len()} else {word.floor_char_boundary(word.len().saturating_sub(1))};
        buf.extend_from_slice(&word.as_bytes()[..cut]);
        if seed&2!=0 {
            buf.push((i&127) as u8);
            buf.extend_from_slice(INPUTS[(seed>>16) as usize%INPUTS.len()].as_bytes());
        }
        if seed&8!=0 {buf.extend_from_slice("🌸}".as_bytes())}
        let s=std::str::from_utf8(&buf).unwrap();
        let expected=format_refusal_guidance(s);
        assert_eq!(expected,laser(s),"{i}: {s:?}");
        if i%7==0 {assert_eq!(expected,guidance_parts(s,96),"{i}: {s:?}")}
        if i%13==0 {
            buf.insert(n,128+(i%128) as u8);
            assert!(std::str::from_utf8(&buf).is_err());
            let mut dst=[51;256];
            assert_eq!(k::at_format_refusal_guidance(&buf,&mut dst).unwrap(),-1,"{i}: {buf:?}");
            assert_eq!(dst,[51;256]);
            invalid+=1;
        }
        compared+=1;
    }
    for byte in 0..=255 {
        let mut dst=[0;256];
        let got=k::at_format_refusal_guidance(&[byte],&mut dst).unwrap();
        assert_eq!(got,if byte<128 {0} else {-1},"{byte}");
    }
    for key in INPUTS {
        for start in 64..100 {
            let s=format!("prop.navigationGrabber{}{}{}{}","λ".repeat(start/2),key,"音".repeat(60),key);
            assert_eq!(format_refusal_guidance(&s),guidance_parts(&s,96),"{s:?}");
        }
    }
    println!("{compared} {invalid}");
    for i in 0..9 {
        let (a,b)=if i%2==0{(run(false),run(true))}else{let b=run(true);(run(false),b)};
        println!("{} {} {} {} {} {}",a.0,b.0,a.1,b.1,a.2,b.2)
    }
}
