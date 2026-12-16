use engine_k as k;
let n=std::env::var("TE_COUNT").unwrap().parse::<usize>().unwrap();
let mut done=0usize;
let mut seed=0x6a09e667f3bcc909u64;
let mut draw=|| {
    seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;
    seed
};
let arm=cfg!(target_arch="aarch64");
let f=|i:usize,r:u64|match i%32 {
    0=>0.,1=>-0.,2=>f64::INFINITY,3=>f64::NEG_INFINITY,4=>f64::NAN,5=>f64::from_bits(1),
    6=>-f64::from_bits(1),7=>f64::MAX,8=>f64::MIN,_=>f64::from_bits(r)
};
let small=|i:usize,r:u64|match i%32 {
    0=>0.,1=>-0.,2=>f32::INFINITY,3=>f32::NEG_INFINITY,4=>f32::NAN,5=>f32::from_bits(1),
    6=>-f32::from_bits(1),7=>f32::MAX,8=>f32::MIN,_=>f32::from_bits(r as u32)
};
let same=|a:f64,b:f64|a.to_bits()==b.to_bits() || a.is_nan() && b.is_nan();
