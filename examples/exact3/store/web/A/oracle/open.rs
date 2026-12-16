    println!("\tvar complete: FixedArray[u64,207]=fixed_new()");
    println!("\tvar layout: FixedArray[u64,707]=fixed_new()");
    println!("\tvar meter: FixedArray[u64,1]=fixed_new()");
    println!("\tcomplete[0]=91\n\tlayout[0]=92");
    println!("\tif sw_a_open_slots(b: data.as_slice(), lo: {store}, hi: 0, rule: {mode}, edit slots: complete.as_mut_slice(), edit layout: layout.as_mut_slice(), edit meter: meter.as_mut_slice())!={code}: return false");
    println!("\tif meter[0]!={charge}: return false");
    if let Ok(v)=result {
        let at=v.roots.iter().position(|&s|s==Some(v.root)).unwrap();
        println!("\tif complete[0]!={at} or complete[1]!={}: return false",v.anchor);
        println!("\tif complete[182]!={} or complete[184]!={}: return false",v.root.store as u64,v.root.generation);
        println!("\tif layout[8]!={}: return false",v.layout.files.len());
        println!("\treturn layout[0]=={} and layout[2]=={}",v.layout.store as u64,v.layout.commit);
    } else {
        println!("\treturn complete[0]==91 and layout[0]==92");
    }
}
