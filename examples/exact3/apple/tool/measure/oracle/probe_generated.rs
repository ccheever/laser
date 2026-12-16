mod k {include!("abi/probes.rs");}
mod catalogue {
    include!("catalogue.rs");
    pub fn exercise(seed:u64, s:&str, entry:&str, name:&str){
        assert_eq!(u32_formatter(name),super::k::at_measure_formatter(name.as_bytes()).unwrap(),"{seed} {name:?}");
        let answer=scan(s,entry);
        let mut stats=[0;7];
        let mut out=vec![0;answer.input_rows];
        assert!(super::k::at_measure_scan(s.as_bytes(),entry.as_bytes(),&mut stats,&mut out).unwrap(),"{seed} {s:?} {entry:?}");
        assert_eq!(stats.map(|i|i as usize),[answer.input_rows,answer.input_bytes,answer.copied_bytes,
            answer.rows,answer.export as usize,answer.probes,answer.roots.len()],"{seed} {s:?} {entry:?}");
        for (r,text) in out.iter().zip(answer.roots) {
            let start=(r>>32) as usize;
            assert_eq!(&s[start..start+*r as u32 as usize],text,"{seed} {s:?}");
        }
    }
    pub fn name(n:u64)->String{
        let [p,m,t]=U32_FORMATTER;
        let noise=match n%6 {0=>"_",1=>"\0",2=>"\n",3=>"ß",_=>""};
        format!("{p}{n}{noise}{m}a{n:x}{t}")
    }
}
mod inputs {
    include!("check.rs");
    pub fn exercise(seed:u64,s:&str){
        let roots=input_roots(s);
        let mask=super::k::at_measure_inputs(s.as_bytes()).unwrap();
        let expected=INPUT_ROOTS.iter().enumerate().fold(0,|x,(i,r)|x|((roots.contains(r) as u32)<<i));
        assert_eq!(mask,expected,"{seed} {s:?}");
    }
}
fn main(){
    let total:usize=std::env::args().nth(1).unwrap().parse().unwrap();
    let tokens=["_exact","__exact","exact","::scroll_turn","::{closure}","<fn()->X>","<>","{}","::advance_steps",
        "CoreEngine>::clock","collection_feedback","\r\n","\n","\r","SelectionTable","11exact_style10read_trace",
        "from_slice","_8contract","PrimitiveVisitor","::","\0",".","_8contractfrom_slice",""];
    let mut n=71u64;
    let mut checked=0;
    for i in 0..total {
        let mut s=String::new();
        for _ in 0..i%11 {
            n=n.wrapping_mul(6364136223846793005).wrapping_add(1);
            s+=tokens[(n>>32) as usize%tokens.len()];
        }
        let name=catalogue::name(n);
        if i%3==0 {s+="\n";s+=&name}
        if i%7==0 {s+=&String::from_utf8_lossy(&[(i/7) as u8]);}
        if i%65536==1 {s+=&"<".repeat(8192);s+=&">".repeat(8192);}
        let entry=if i%2==0{"exact"}else{""};
        catalogue::exercise(n,&s,entry,&name);
        inputs::exercise(n,&s);
        checked+=1;
    }
    println!("{checked}");
}
