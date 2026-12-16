mod k { include!(env!("BINDINGS")); }
type Checked<T> = Result<T,String>;
#[derive(Copy, Clone)]
struct Id(u32);
struct Row { source: Id, slot: Id, name: Id }
struct Plan<'a> {
    fetches: &'a [Row], resources: &'a [Row], mutations: &'a [Row],
    slots: &'a [Row], sources: &'a [Row], strings: &'a [&'a str],
}
impl Plan<'_> {
    fn str(&self, id:Id) -> &str { self.strings[id.0 as usize] }
}
mod reference {
    use super::*;
    include!("local_request_rows.rs");
}

fn main() {
    let long="λ".repeat(4096);
    let strings=["","\u{0}","x\ny","🦀","é","\u{7f}",&long,"x\ny"];
    let mut text=Vec::new();
    let strs:Vec<u32>=strings.iter().flat_map(|s|{
        let pair=[text.len() as u32,s.len() as u32];
        text.extend_from_slice(s.as_bytes());
        pair
    }).collect();
    let mut state=0x8496f03bu32;
    let mut next=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223); state>>29};
    let mut counts=[0usize;2];
    let mut buf=vec![0;text.len()+128];
    for i in 0..1_000_000 {
        let rows:[Row;8]=std::array::from_fn(|_|Row{source:Id(next()),slot:Id(next()),name:Id(next())});
        let fetches=&rows[..(next()%3) as usize];
        let resources=&rows[2..2+(next()%3) as usize];
        let mutations=&rows[4..4+(next()%3) as usize];
        let plan=Plan{fetches,mutations,resources,slots:&rows,sources:&rows,strings:&strings};
        let expected=reference::local_request_rows(&plan);
        let names=rows.each_ref().map(|row|row.name.0);
        let fetch=rows.each_ref().map(|row|row.source.0);
        let slots=rows.each_ref().map(|row|row.slot.0);
        let mut res=[0;14];
        for (j,r) in resources.iter().enumerate(){res[j*7]=r.name.0;}
        let call=|dst:&mut [u8]| k::web_mutation_first_request(&fetch[..fetches.len()],&names,
            &res[..7*resources.len()],&slots[4..4+mutations.len()],&names,&strs,&text,dst).unwrap();
        let want=expected.as_ref().err().map_or("",String::as_str);
        if !want.is_empty(){assert_eq!(call(&mut buf[..want.len()-1]),-1,"short {i}");}
        let n=call(&mut buf[..want.len()]);
        assert_eq!(n,want.len() as i64,"case {i} {names:?} {fetch:?} {slots:?}");
        assert_eq!(&buf[..n as usize],want.as_bytes(),"case {i} {names:?} {fetch:?} {slots:?}");
        counts[expected.is_err() as usize]+=1;
    }
    println!("{} {}",counts[0],counts[1]);
}
