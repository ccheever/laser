fn harvest(mut emit: impl FnMut(u64,&str,u64)) {
    let mut case = |cores, s: &str| emit(cores as u64,s,recipe_runner::jobs_for(cores,s).unwrap_or(0) as u64);
    for s in ["default","6","100","-4","-100","0","","2.5","-0","+0","-","+"," +5","5 ","+1","01","36","-36","-35","35","37","-37","2147483648","-2147483649","2147483647","-2147483648","123456789012345","defaultx","DEFAULT","/","9",":","1_0"] {
        case(36,s);
    }
    let mut seed = 773u32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        case((seed%81+1) as usize,&((seed as i32)%121).to_string());
    }
    case(4294967296,"-2147483648");
    case(4294967296,"2147483647");
}
