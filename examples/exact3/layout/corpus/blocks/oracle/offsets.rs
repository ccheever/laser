fn main(){
    std::panic::set_hook(Box::new(|_|{}));
    let mut x=1186u64;
    let names=["zero-over-zero","positive-over-zero","negative-over-zero","percentage-indeterminate","negative-zero-divisor"];
    let mut refused=0;
    for _ in 0..1_000_000{
        x=x.wrapping_mul(6364136223846793005).wrapping_add(1);
        let key=names[(x>>28) as usize%5];
        let mut s=key.to_owned();
        match x%8 {
            0=>s.truncate((x>>8) as usize%s.len()),
            1=>s.push(char::from((x>>32) as u8)),
            2=>s=format!("{x:x}"),
            _=>()
        }
        let actual=lc::lc_blocks_displacement(s.as_bytes()).unwrap();
        match std::panic::catch_unwind(||controls::calc(&s)){
            Ok(value)=>assert_eq!(actual,value),
            Err(e)=>{
                assert_eq!(actual,i32::MIN);
                assert_eq!(e.downcast_ref::<String>().unwrap(),&format!("unknown displacement {s}"));
                refused+=1;
            }
        }
    }
    println!("{}",serde_json::json!({"unknown":refused,"known":1_000_000-refused}));
}
