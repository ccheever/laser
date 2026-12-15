use crate::pinned_plan as exact_plan;
use exact_plan::Value;
use crate::resource;
pub fn compare(){
    let edges=[0u64,1,1<<63,0x7ff0000000000000,0xfff0000000000000,0x7ff8000000000001,0x8000000000000001,
        0x7fefffffffffffff,0x0010000000000000,0x3ff0000000000000];
    let mut seed=914216u64;
    let (mut tmp,mut dst)=([0;256],[0;256]);
    let mut rejected=0;
    let mut checked=0;
    for i in 0..1_000_000{
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let bits=edges.get(i).copied().unwrap_or(seed);
        let v=Value::Number(f64::from_bits(bits));
        let raw=if i%2==0{"\u{2028}<\"è"}else{"-->"};
        let (v,words,text)=if i>10 && i%32==0 {
            (Value::record(vec![Value::some(v),Value::str(raw),Value::list(vec![Value::Unit])]),
             vec![7,3,5,0,2,bits,3,raw.len() as u64,6,1,0,0],raw)
        }else{(v,vec![2,bits],"")};
        let expected=js_value(&v);
        let n=crate::k::web_transaction_literal(&words,text.as_bytes(),&mut tmp,&mut dst).unwrap();
        if let Some(w)=expected{
            assert_eq!(n,w.len() as i64,"bits {bits:x}: {w}");
            assert_eq!(&dst[..n as usize],w.as_bytes(),"bits {bits:x}");
        }else{assert_eq!(n,0);rejected+=1;}
        checked+=1;
    }
    println!("{}",serde_json::json!({"bits":checked,"nonfinite":rejected,"edges":edges}));
}
