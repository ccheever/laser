#![allow(dead_code)]
#[path="observed.rs"] mod g2;
#[path="reference_sort.rs"] mod reference;
enum Blend { Opaque, Alpha, Add }
enum Order { Y, Key(i32) }
#[derive(Clone, Copy)]
struct Vec2 { x:f32, y:f32 }
mod refusal { pub fn order_y(_:f32)->! { panic!("invalid y") } }

thread_local! { static CALLS:std::cell::RefCell<Vec<(&'static str,Vec<u32>)>>=Default::default(); }
fn record(name:&'static str,args:&[u32]) { CALLS.with(|c|c.borrow_mut().push((name,args.to_vec()))) }
fn watch<T>(name:&str, args:&[u32], f:impl FnOnce()->T)->(Option<T>,bool) {
    let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok();
    let calls=CALLS.take();
    (result,calls.len()==1 && calls[0].0==name && calls[0].1==args)
}
fn main() {
    std::panic::set_hook(Box::new(|_|{}));
    let mut totals=[0;5];
    for row in include_str!("vectors.txt").lines().filter_map(|s|s.strip_prefix("sort ")) {
        let v:Vec<u32>=row.split_whitespace().map(|s|s.parse().unwrap()).collect();
        let key=u64::from(v[5])|(u64::from(v[6])<<32);
        let y=f32::from_bits(v[4]);
        let expected=std::panic::catch_unwind(||reference::rekey_y(key,y)).ok();
        for (i,call) in [live::rekey_y, removed::rekey_y, partial::rekey_y].into_iter().enumerate(){
            let (result,seen)=watch("g2_rekey_y",&[v[5],v[6],v[4]],||call(key,y));
            assert_eq!(result,expected);
            match i {
                0=>{assert!(seen,"missing rekey_y at {key:x}, {:x}",v[4]); totals[0]+=1;},
                1=>{assert!(!seen); totals[2]+=1;},
                _=>{assert_eq!(seen,!(y>=0.0)); totals[3]+=u32::from(!seen);}
            }
        }
    }
    assert!(totals[3]<totals[0]);
    for i in 0..4 {
        for x in [-1.0,-0.0,0.0,1.0,f32::INFINITY,f32::NAN] {
            let mut v=[2.0;4];
            v[i]=x;
            let p=Vec2{x:v[0],y:v[1]};
            let s=Vec2{x:v[2],y:v[3]};
            let args=v.map(f32::to_bits);
            let rect=std::panic::catch_unwind(||Rust::validate_rect("rect",p,s)).ok();
            let clip=std::panic::catch_unwind(||Rust::validate_clip(Some(v))).ok();
            for call in [Live::validate_rect,Fallback::validate_rect] {
                assert_eq!(watch("g2_hud_rect",&args,||call("rect",p,s)),(rect,true));
            }
            assert_eq!(watch("g2_hud_rect",&args,||Live::validate_clip(Some(v))),(clip,true));
            assert_eq!(watch("g2_hud_rect",&args,||Fallback::validate_clip(Some(v))),(clip,false));
            totals[1]+=2;
            totals[4]+=1;
        }
    }
    for n in totals {println!("{n}");}
}
