// Rust supplies exact midpoint answers and fixed-point table entries.
fn number_edges() {
    start(300);
    for j in 1..=27u32 {
        let factor=5u128.pow(j);
        let v=(1u128<<(64+factor.ilog2()))/factor;
        println!("\tif base_inverse({j})!={v}: return false");
    }
    end();
    let mut examples = vec![
        "00.0001234567890123456789012345678900", "1e3", "+123456789012345678901234", "700649232162408535461864791644958065640130970938257885878534141944895541342930300743319094181060791015625e-150", "700649232162408535461864791644958065640130970938257885878534141944895541342930300743319094181060791015626e-150", "8e-46", "1e-325", "1e-47",
        "2.47032822920623272088284396434110686182529901307162382212792841250337753635e-324",
        "1.00000000000000011102230246251565404236316680908203125",
        "1.00000000000000011102230246251565404236316680908203126",
        "1.00000000000000033306690738754696212708950042724609375",
        "1.000000059604644775390625","1.000000059604644775390626",
        "1.000000178813934326171875","2.2250738585072014e-308",
        "9007199254740992","1234567890123456789e8","0.000000000000000123456789012345678912"
    ].into_iter().map(str::to_string).collect::<Vec<_>>();
    for midpoint in ["1.00000000000000011102230246251565404236316680908203125",
                     "1.000000059604644775390625"] {
        for digits in [799,800,801,837] {
            let prefix=format!("{midpoint}{}", "0".repeat(digits-midpoint.len()));
            for tail in [0,1] { examples.push(format!("{prefix}{tail}")); }
        }
    }
    examples.extend(["8388609.49999999","8388609.5","8388609.50000001"].map(str::to_owned));
    for j in 1..=27 {
        examples.push(format!("9345678901234567891e-{j}"));
        examples.push(format!("9345678901234567891e{j}"));
    }
    for (idx,group) in examples.chunks(8).enumerate() {
        start(301+idx);
        println!("\tvar v: FixedArray[u64, 1]=fixed_new()");
        for s in group {
            for (single,bits) in [(true,s.parse::<f32>().unwrap().to_bits() as u64),
                                  (false,s.parse::<f64>().unwrap().to_bits())] {
                println!("\tif base_float(s: {}, single: {single}, edit dst: v.as_mut_slice())!=0 or v[0]!={bits}: return false",lit(s.as_bytes()));
            }
        }
        end();
    }
    start(320);
    println!("\tvar d: FixedArray[u8, 64]=fixed_new()");
    for b in [0x4b800000,0x4c000000,0x4c000001,0x4c000002,0x4c000003,0x4c000004,0x4d000001,0x4e000003,0x4e000013] {
        let s=f32::from_bits(b).to_string();
        println!("\tif base_display(bits: {b}, single: true, json: false, edit dst: d.as_mut_slice())!={}: return false",s.len());
        bytes("d",s.as_bytes());
    }
    end();
}

// Ties where Display rounds up and JSON rounds to even, in both
// directions. Include the exact-length and one-short writes.
fn audit_numbers() {
    for (i,x) in [0.0f64, -0.0, 1125899906842624.25,1125899906842624.75,
                  1125899906842625.25,1125899906842625.75].into_iter().enumerate() {
        start(400+i);
        println!("\tvar buf: FixedArray[u8, 64]=fixed_new()");
        for json in [false,true] {
            let want=if json {serde_json::to_string(&x).unwrap()} else {x.to_string()};
            let n=want.len();
            for len in [n-1,n,n+1] {
                println!("\tif base_display(bits: {}, single: false, json: {json}, edit dst: buf.as_mut_slice().take_mut({len}))!={}: return false",
                         x.to_bits(), if len<n {-1} else {n as i64});
                if len>=n { bytes("buf",want.as_bytes()); }
            }
        }
        let y=[0,1,-1,10,i64::MAX,i64::MIN][i];
        let want=y.to_string();
        let n=want.len();
        for len in [n-1,n,n+1] {
            println!("\tif base_digits(bits: {}, is_signed: true, edit dst: buf.as_mut_slice().take_mut({len}))!={}: return false",
                     y as u64, if len<n {-1} else {n as i64});
            if len>=n { bytes("buf",want.as_bytes()); }
        }
        end();
    }
    // Sample random binary32 round trips on each target.
    let mut word=29474653;
    for i in 0..10 {
        start(410+i);
        println!("\tvar v: FixedArray[u64, 1]=fixed_new()");
        for _ in 0..10 {
            word=seed(word);
            let x=f32::from_bits(word as u32);
            if !x.is_finite() { continue; }
            let s=x.to_string();
            println!("\tif base_float(s: {}, single: true, edit dst: v.as_mut_slice())!=0 or v[0]!={}: return false",lit(s.as_bytes()),x.to_bits());
        }
        end();
    }
}
