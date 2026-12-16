fn emit(games: Vec<(String,u32,bool,bool)>) {
    let mut seed = 0x75aa_u32;
    for i in 0..10 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let index=match i {0..=2=>i,3=>u32::MAX,_=>seed};
        let (name,factory,digest,assets)=games.get(index as usize).cloned().unwrap_or_default();
        println!("pub fn test_registry_{i}() -> bool:");
        println!("\tlet game=gas_game({index})");
        println!("\tif game.factory!={factory} or game.digest!={digest} or game.assets!={assets}: return false");
        println!("\tvar buf: FixedArray[u8, 8]=fixed_new()");
        for n in 0..=8 {
            let bytes=if name.len()<=n {name.as_str()} else {""};
            println!("\tif gas_name(index: {index}, edit dst: buf.as_mut_slice().take_mut({n}))!={}: return false",bytes.len());
            if !bytes.is_empty() {println!("\tif not buf.as_slice().eq_at(0,b\"{bytes}\"): return false");}
            else {println!("\tif buf[0]!=0: return false");}
        }
        println!("\treturn true");
    }
}
