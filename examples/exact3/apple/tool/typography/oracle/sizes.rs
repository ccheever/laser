use std::{collections::BTreeSet, cell::RefCell};
use serde_json::{json,Value};
fn observe(row:&Value, sizes:&RefCell<BTreeSet<u32>>) {
    include!("size_check.inc");
}

fn record(data:&[(bool,Option<f64>)]) {
    let sizes=RefCell::new(BTreeSet::new());
    let mut bytes=Vec::new();
    for &(dynamic,size) in data {
        let row=json!({"dynamic":dynamic,"fontSize":size});
        observe(&row,&sizes);
        bytes.push(dynamic as u8 + 2 * size.is_some() as u8);
        bytes.extend(size.unwrap_or_default().to_le_bytes());
    }
    let key=if sizes.borrow().len()==1 {sizes.borrow().first().copied()} else {None};
    let hex=bytes.iter().map(|b|format!("{b:02x}")).collect::<String>();
    println!("{}",json!([hex,sizes.borrow().len()==2,key]));
}

fn main() {
    let a=(true,Some(17.));
    let b=(true,Some(33.));
    let c=(true,Some(17.015625));
    record(&[]);
    record(&[a,b]);
    record(&[a,a,b,a,b,b]);
    record(&[a,b,c]);
    record(&[b,a,a,c,b]);
    record(&[a,(false,b.1),(true,None),(false,None)]);
    record(&[a,b,(false,c.1),(true,None),(false,None)]);
    record(&[a,(true,Some(17.015625_f64.next_down()))]);
    record(&[a,c]);
    record(&[(true,Some(-3.)),(true,Some(0.)),b]);
    record(&[(true,Some(67108864.)),(true,Some(f64::MAX))]);
    for n in [-1.,-0.,0.,1./64.,1.,17.1,33.,65536.,67108864.,f64::MAX] {
        for size in [n.next_down(),n,n.next_up()] {
            if size.is_finite() {record(&[(true,Some(size))]);}
        }
    }
    let mut seed=9137u32;
    for i in 0..32 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        record(&[(true,Some((1.+seed as f64/4294967296.)*2f64.powi(i-6)))]);
    }
}
