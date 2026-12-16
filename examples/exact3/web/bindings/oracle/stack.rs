// Supplement the 27 entry generators with the arithmetic and malformed
// programs described by the second audit. Run both real evaluators.
fn compare_stack_programs(n: usize) -> (usize, usize, usize) {
    let mut raw = contract::compile("component App\n  view\n    text \"Hello\"\n").unwrap();
    let offset = raw.code.len();
    let q = 0xfffc224d919a8a2d;
    let s = 0x7ff0000000000001;
    let z = 1_u64 << 63;
    let inf = f64::INFINITY.to_bits();
    let special = [0,z,1,z|1,inf,z|inf,q,s,0x7ff8000000000000,z|s,1f64.to_bits(),
        (-1f64).to_bits(),2f64.to_bits(),f64::MAX.to_bits(),f64::MIN_POSITIVE.to_bits(),q^1];
    let number = |v: u64| {
        let mut code = vec![0];
        code.extend(v.to_le_bytes());
        code
    };
    let binary = |a,b,op| {
        let mut code=number(a);
        code.extend(number(b));
        code.extend([op,40]);
        code
    };
    let mut edges=vec![vec![],vec![4],vec![3,4,40],vec![0,1],vec![50],vec![255],vec![3,32,40],vec![36,40]];
    for i in (0u32..=16).chain([0xffff,0x10000,u32::MAX]) {
        let mut code=vec![13];
        code.extend(i.to_le_bytes());
        code.push(40);
        edges.push(code);
    }
    for op in 15..=19 {
        for (a,b) in [(q,s),(s,q),(q,q^1),(s,s^1^2),(0x7ff8000000000000,s)] {
            edges.push(binary(a,b,op));
        }
    }
    for v in [q,s,z] {
        let mut code=number(v);
        code.extend([20,40]);
        edges.push(code);
    }
    for (a,b,op) in [(inf,inf,16),(0,inf,17),(0,0,18),(1f64.to_bits(),0,19),
        (inf,1f64.to_bits(),19),(z,z,15),(z,0,15),(1,2f64.to_bits(),18),
        (f64::MAX.to_bits(),2f64.to_bits(),17)] {
        edges.push(binary(a,b,op));
    }
    for shift in [-1.,0.,2.] {
        for sign in [1.,-1.] {
            let x: f64=sign*(9007199254740992.+shift);
            for divisor in [3f64,-3.] {
                edges.push(binary(x.to_bits(),divisor.to_bits(),19));
            }
        }
    }
    let mut seed=0x381ae3bdcb50a10d_u64;
    let mut next=|| {
        seed^=seed<<13;
        seed^=seed>>7;
        seed^=seed<<17;
        seed
    };
    let value=|word:u64| if word&1==0 {special[(word>>8) as usize%16]} else {word.rotate_left(21)};
    let mut refused=0;
    let mut nan=0;
    for i in 0..n+edges.len() {
        let mut body=if i<edges.len() {edges[i].clone()} else {number(value(next()))};
        if i>=edges.len() {
            for _ in 0..1+next()%4 {
                let op=15+(next()%12) as u8;
                if op!=20 {body.extend(number(value(next())))}
                body.push(op);
                if next()%4==0 {body.extend([5,32])}
                if op>=21 { break }
            }
            body.push(40);
        }
        let code=raw.code.to_mut();
        code.truncate(offset);
        code.extend(&body);
        let root=Code {offset: offset as u32,len:body.len() as u32};
        let plan=Plan::new(&raw);
        let mut expected=vec![];
        let mut actual=vec![];
        if let Some(v)=constants::evaluate(&plan,root) {
            if let exact_plan::Value::Number(x)=&v {nan+=usize::from(x.is_nan())}
            encode_value(&v,&mut expected)
        } else {refused+=1}
        if let Some(v)=adapter_constants::evaluate(&plan,root) {
            encode_value(&v,&mut actual)
        }
        assert_eq!(actual,expected,"stack program {i}: {body:?}");
    }
    (edges.len(),refused,nan)
}
