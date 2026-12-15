fn narrow_vectors(){
    for (i,x) in [0u64,1,254,255,256,65534,65535,65536,2147483647,2147483648,
        4294967294,4294967295,4294967296,4294967297,i64::MAX as u64,1<<63,
        (-2147483649i64) as u64,(-2147483648i64) as u64,u64::MAX].into_iter().enumerate() {
        start(i);
        println!("\tlet raw: u64={x}");
        for (name,want) in [("to_u32",u32::try_from(x).map_or(-1,i64::from)),
                ("to_u16",u16::try_from(x).map_or(-1,i64::from)), ("to_u8",u8::try_from(x).map_or(-1,i64::from)),
                ("signed_u32",u32::try_from(x as i64).map_or(-1,i64::from)),
                ("to_i32",i32::try_from(x as i64).map_or(-2147483649,i64::from))] {
            let arg=if name=="signed_u32" || name=="to_i32" { "as_i64(raw)".to_string() } else {x.to_string()};
            println!("\tif base_{name}({arg})!={want}: return false");
        }
        for (stride,prefix) in [(0,0),(1,0),(1,1),(2,1),(u32::MAX,u32::MAX)] {
            let expected=u32::try_from(x).ok().and_then(|n|n.checked_mul(stride)).and_then(|n|n.checked_add(prefix));
            println!("\tif base_extent(count: {x}, stride: {stride}, prefix: {prefix})!={}: return false",expected.map_or(-1,i64::from));
        }
        end();
    }
}
fn sizes_vectors(){
    for (j,n) in [0u32,1,65536,u32::MAX].into_iter().enumerate() {
        start(j);
        println!("\tif base_usize_u32({n})!={}: return false",u32::try_from(n as usize).unwrap());
        end();
    }
    start(4);
    println!("\tlet m: usize=~0\n\tlet wide=as_u64(m)>4294967295");
    println!("\tif not base_fits_usize(4294967295): return false");
    for x in [0x100000000u64, u64::MAX] {
        println!("\tif base_fits_usize({x})!=wide: return false");
    }
    println!("\tif wide and base_usize_u32(m)!=-1: return false\n\tif not wide and base_usize_u32(m)!=4294967295: return false");
    end();
}
