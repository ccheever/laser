use exact_core_cost::{drive::*,judge::*,*};
fn main() {
    schedules();
    for n in [1,2,3,10,24,60,100,1000,10000] {
        for (i,(s,op,law)) in rows_laws(n).into_iter().enumerate() {
            let code=match op {Op::Boot=>0,Op::Press(_)=>1,Op::Equal=>2,Op::One(_)=>3,Op::All=>4,Op::Insert(_)=>5,Op::Remove(_)=>6,Op::Move=>7,Op::Scroll=>8,Op::Parent=>9};
            let at=match op {Op::Press(i)|Op::One(i)|Op::Insert(i)|Op::Remove(i)=>i,_=>0};
            let data=body(n,op);
            println!("row {n} {i} {} {code} {at} {} {} {} {}",s as u32,law as u32,rows_name(s,op,n),data.len(),hash(&data));
        }
    }
}
fn hash(data:&[u8])->u32{
    data.iter().fold(0u32,|h,&c|h.wrapping_mul(31).wrapping_add(c as u32))
}
fn schedules() {
    let plan=decode(product::notes::BYTES);
    for n in [3,24,60] {
        for name in notes::SCHEDULES {
            let r=notes::schedule(core(&plan).unwrap(),name,n);
            let p=notes::schedule(product::notes::core(&plan),name,n);
            let class=notes::compare(&r,&p).unwrap();
            let urls=p.frames.iter().map(|(_,s)|s).collect::<Vec<_>>();
            println!("schedule {n} {name} {class:?} {}",serde_json::json!([p.lines,urls]));
        }
    }
}
