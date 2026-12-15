include!("modules.rs");

fn blend(b: u32) -> Blend {
    [Blend::Opaque, Blend::Alpha, Blend::Add][b as usize]
}

fn random(state: &mut u32) -> u32 {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    *state
}

fn row(label: &str, words: &[u32]) {
    print!("{label}");
    for word in words { print!(" {word}"); }
    println!();
}

fn halves(x:u64) -> [u32;2] { [x as u32, (x>>32) as u32] }

fn order_case(b:u32, l:i16, mode:u32, w:u32, next:u32) {
    let order = if mode==0 { Order::Y } else { Order::Key(w as i32) };
    let packed=std::panic::catch_unwind(||sort::pack(blend(b),l,order,f32::from_bits(w)));
    let key=packed.unwrap_or(u64::MAX);
    let decoded=match sort::decode_order(key) {
        Order::Y => 0, Order::Key(k)=> (1u64<<32)|k as u32 as u64
    };
    let moved=std::panic::catch_unwind(||sort::rekey_y(key,f32::from_bits(next))).unwrap_or(u64::MAX);
    let band=[sort::OPAQUE_KEYS,sort::ALPHA_KEYS,sort::ADD_KEYS][b as usize].clone();
    let mut words=vec![b,l as u16 as u32,mode,w,next];
    for x in [key,decoded,moved,band.start,band.end] {words.extend(halves(x));}
    row("sort",&words);
}

#[cfg(not(benchmark))]
fn main(){
    std::panic::set_hook(Box::new(|_|{}));
    let mut seed=2031;
    for i in 0..2 {
        let (key,y)=fixture(i);
        order_case(0,0,0,y.to_bits(),0);
        order_case(0,0,1,key as u32,y.to_bits());
    }
    for w in fixture_keys().into_iter().chain([0,1,0x80000000,0x80000001,0x7f7fffff,0xff7fffff,0x7f800000,0xff800000,0x7fc00001,u32::MAX]) {
        for mode in 0..2 { for layer in [i16::MIN,-1,0,i16::MAX] {
            order_case(mode+1,layer,mode,w,w);
        }}
    }
    for i in 0..128 {
        order_case(i%3,random(&mut seed) as i16,i%2,random(&mut seed),random(&mut seed));
    }
}
#[cfg(benchmark)]
include!("bench.rs");
