include!("adapter/names.rs");
fn next(seed:&mut u32)->u32{
    *seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}
fn text(seed:&mut u32, count:usize)->String{
    (0..count).map(|_|{
        let r=next(seed);
        match r>>28{
            0=>'@',1=>'#',2=>'\0',3=>'\n',4=>'\r',5=>'\u{10ffff}',
            6..=9=>char::from((r>>16) as u8),
            _=>char::from_u32(r%0x110000).unwrap_or('\u{fffd}')
        }
    }).collect()
}
fn main(){
    let mut seed=0x51da_72f1;
    let mut count=0;
    for i in 0..1_000_000u32{
        let len=if i<4{NAME_PART-1+usize::try_from(i).unwrap()}else{usize::try_from(next(&mut seed)>>27).unwrap()};
        let name=text(&mut seed,len);
        let component=text(&mut seed,if i<4{len}else{len/2});
        let n=next(&mut seed);
        assert_eq!(lifted_name(&name,n),contract_syntax::inline::lifted(&name,n),"case {i} {name:?} {n}");
        assert_eq!(hoisted_name(&component,&name),contract_syntax::inline::hoisted(&component,&name),"case {i} {component:?} {name:?}");
        count+=1;
    }
    println!("{count}");
}
