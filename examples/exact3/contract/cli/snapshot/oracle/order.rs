mod cli_k {include!("abi/order.rs");}
struct Field {ty:usize}
struct Item(usize);
impl Item {
    fn conforms(&self,plan:&[u8],ty:usize)->bool{plan[ty+self.0]!=0}
}
include!("reorder.rs");
fn main(){
    let limit=std::env::args().nth(1).map(|s|s.parse::<usize>().unwrap());
    let mut seed=493u32;
    for i in 0..limit.unwrap_or(40){
        let n=if i<17 {if i==0 {0}else{2}} else{i%9};
        let mut m=Vec::new();
        for j in 0..n*n{
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            m.push(if i<17 {((i-1)>>j&1)as u8}else{u8::from(seed>>28<i as u32%17)});
        }
        let fields=(0..n).map(|x|Field{ty:x*n}).collect::<Vec<_>>();
        let values=(0..n).map(Item).collect::<Vec<_>>();
        let want=original(&m,&fields,&values);
        assert_eq!(adapted(&m,&fields,&values),want,"{i} {m:?}");
        if limit.is_none(){println!("{n}\t{}\t{want}",m.iter().map(u8::to_string).collect::<String>());}
    }
    if let Some(n)=limit{println!("{n}");}
}
