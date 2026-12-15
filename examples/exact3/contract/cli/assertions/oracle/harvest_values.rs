use exact_plan::Value;
include!("value.rs");

fn values() -> Vec<Value> {
    use Value::*;
    let mut vs=vec![Unit, Bool(false), Bool(true), Option(None), Value::some(Bool(true)),
        Value::some(Value::some(Option(None))),Value::list(vec![]),Value::record(vec![]),
        Value::str(""),Value::str("a\t😀\0\n\"\\\r\u{7f}\u{200b}\u{300}"),Value::str("Tea (L) x5")];
    for n in [0.,-0.,1.,-1.,2.,4.,5.,99.,0.1,1e-6,1e-7,1e21,1e20,1.2345678901234567,
        f64::MAX,f64::MIN_POSITIVE,f64::from_bits(1),f64::INFINITY,f64::NEG_INFINITY,f64::NAN] {
        vs.push(Number(n));
    }
    vs.push(Value::list(vec![Value::some(Value::record(vec![Value::str("hi"),Unit])),Bool(true),Number(42.)]));
    vs.push(Value::record(vec![Value::list(vec![Number(f64::INFINITY)])]));
    vs.push(Value::some(Number(f64::NAN)));
    vs
}

fn assertion_vectors() {
    use Value::*;
    let vs=values();
    for x in &vs {
        let bytes=hex(&prefix(x));
        println!("format\t{bytes}\t{}",hex(format_value(x).as_bytes()));
        println!("finite\t{bytes}\t{}",value_is_finite(x));
        for y in [Some(x),None,Some(&Bool(false)),Some(&Number(0.)),Some(&Number(f64::INFINITY))] {
            let code=match y {
                Some(y) => match exact_core_eval::equal(x,y) {
                    Some(true)=>0, None=>2,
                    Some(false) if matches!((x,y),(Number(a),Number(b)) if a.is_nan() && b.is_nan())=>4,
                    Some(false)=>1,
                },
                None => if *x==Bool(true) {0} else {3}
            };
            println!("compare\t{bytes}\t{}\t{code}",y.map(|v|hex(&prefix(v))).unwrap_or_default());
        }
    }
    for (a,b,src) in [
        (Number(f64::NAN),Some(Number(f64::NAN)),include_str!("nan.contract")),
        (Number(4.),Some(Number(5.)),include_str!("mismatch.contract")),
        (Bool(false),None,"assert false\ncomponent App:\n  view:\n    text(\"x\")"),
        (Bool(true),None,"assert true\ncomponent App:\n  view:\n    text(\"x\")"),
    ] {
        let msg=match contract::compile(src) {
            Ok(_) => String::new(),
            Err(e)=>{assert_eq!(e.id,"assert-failed"); e.message}
        };
        println!("assert\t{}\t{}\t{}",hex(&prefix(&a)),b.as_ref().map(|x|hex(&prefix(x))).unwrap_or_default(),hex(msg.as_bytes()));
    }
    for name in ["","#locale","#format","#Locale","#localeX","#forma","@data_","@data","@data_products","@foo"] {
        println!("slot\t{}\t{}",hex(name.as_bytes()),name=="#locale" || name=="#format");
        println!("derive\t{}\t{}",hex(name.as_bytes()),name.starts_with("@data_"));
    }
}
