pub fn record() {
    use exact_game_core::publish::Names;
    let keys=["a","abc","","ab","🧩","a\0","é","a1","z"];
    for fault in 0..=2 {
        let mut names=Names::default();
        names.reserve(keys.len());
        let mut seed=10007u64;
        for i in 0..52 {
            if i==12 {
                if fault==1 {names.seed_linear_search();}
                if fault==2 {names.seed_withdrawal_rebuild();}
            }
            seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let name=keys[if i<keys.len(){i}else{(seed>>32) as usize%keys.len()}];
            let op=if i<keys.len(){1}else{seed%3};
            let got=match op {
                0=>names.get(name),
                1=>{names.insert(name,i);Some(0)},
                _=>names.remove(name)
            };
            let [c,s]=names.work();
            let key=name.as_bytes().iter().map(|b|format!("\\x{b:02x}")).collect::<String>();
            println!("N {fault} {i} {op} b\"{key}\" {} {c} {s}",got.map_or(-1,|a|a as i32));
        }
    }
}
