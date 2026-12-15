include!("ascii_sets.rs");
fn ascii_vectors(){
    let s:Vec<_>=(0..=255).collect();
    for (i,&set) in SETS.iter().enumerate(){
        start(i);
        let want=encoded(&s,set);
        let x=lit(&s);
        let m=lit(&mask(set));
        println!("\tvar dst: FixedArray[u8, {}]=fixed_new()",want.len());
        println!("\tif base_percent(s: {x}, set: {i}, edit dst: dst.as_mut_slice())!={}: return false",want.len());
        bytes("dst",&want);
        println!("\tif base_percent_custom(s: {x}, mask: {m}, edit dst: dst.as_mut_slice().take_mut({}))!=-1: return false",want.len()-1);
        end();
    }
    for (j,s) in [b"" as &[u8],b"%%2B+%20%Az%ff%00%aA%F",b"%",b"%3a",b"%FG%a0%F0%0x",b"%0A%Af%ff%g0%0g"].iter().enumerate(){
        start(j+20);
        let want=percent_decode(s).collect::<Vec<_>>();
        println!("\tvar dst: FixedArray[u8, 40]=fixed_new()");
        println!("\tif base_percent_decode(s: {}, edit dst: dst.as_mut_slice().take_mut({}))!={}: return false",lit(s),want.len(),want.len());
        bytes("dst",&want);
        end();
    }
    start(50);
    println!("\tlet s={}\n\tlet upper={}\n\tlet lower={}",lit(&s),lit(&s.to_ascii_uppercase()),lit(&s.to_ascii_lowercase()));
    println!("\tfor i in 0..<256:\n\t\tif base_ascii_byte(c: s[i], upper: true)!=upper[i] or base_ascii_byte(c: s[i], upper: false)!=lower[i]: return false");
    println!("\tif not base_ascii_eq(a: upper, b: lower): return false");
    end();
}
