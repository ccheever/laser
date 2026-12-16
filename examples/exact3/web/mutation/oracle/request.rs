// Run the original non-carried request body on borrowed plan fields.
mod k { include!(env!("BINDINGS")); }
mod sanitize {include!("escape.rs");}
mod exact_plan {
    pub struct FetchesRow {pub params:usize, pub method:usize, pub url:usize, pub body:usize}
}
type Checked<T> = Result<T,String>;
struct Plan {fields:[String;3], names:Vec<String>}
impl Plan {
    fn str(&self,id:usize)->&str {&self.fields[id]}
    fn fetch_parts(&self,n:usize)->impl Iterator<Item=(&str,())> {
        self.names[..n].iter().map(|s|(s.as_str(),()))
    }
}
mod resource {
    include!("quote.rs");
    pub mod sources {
        use crate::{Checked,Plan,exact_plan::FetchesRow};
        pub fn carried(_: &Plan,_:&FetchesRow)->bool {false}
        pub fn request(_: &Plan,_:&FetchesRow)->Checked<String>{unreachable!()}
    }
}
use resource::quote;
include!("request_reference.rs");

fn next(seed:&mut u32)->u32 {
    *seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed ^ (*seed>>16)
}
fn field(seed:&mut u32)->String {
    const TOKENS:&[&str]=&["{","}","\"","\\","<","/","-",">","!","\0","\u{1f}","\u{7f}",
        "\u{2028}","\u{2029}","é","𝄞","\n","script"," ","--","<!--","-->","</script>","漢","\r","\t","\x08","\x0c"];
    let mut s=String::new();
    for _ in 0..next(seed)%9 {s.push_str(TOKENS[next(seed) as usize%TOKENS.len()]);}
    s
}
fn main(){
    let mut seed=0x9b3e172bu32;
    let mut out=Vec::new();
    let mut scratch=Vec::new();
    let mut count=[0usize;2];
    for i in 0..1_000_000 {
        let body=(next(&mut seed)&1) as usize;
        let n=(next(&mut seed)%13) as usize;
        let mut plan=Plan{fields:[field(&mut seed),field(&mut seed),["","body"][body].to_string()],
            names:(0..n).map(|_|field(&mut seed)).collect()};
        if i==0 {plan.fields[1]="x".repeat(1<<20);}
        let row=exact_plan::FetchesRow{method:0,url:1,body:2,params:n};
        let want=request(&plan,&row).unwrap();
        let mut names=String::new();
        let ends:Vec<_>=plan.names.iter().map(|s|{names.push_str(s);names.len() as u32}).collect();
        scratch.resize(want.len(),0);
        out.resize(want.len(),0);
        let mut call=|dst:&mut [u8]|k::web_mutation_request(plan.str(0).as_bytes(),plan.str(1).as_bytes(),
            names.as_bytes(),&ends,body as u8,&mut scratch,dst);
        let got=call(&mut out);
        assert!(matches!(got,Ok(m) if m==want.len() as i64) && out==want.as_bytes(),
            "request {i} {:?} {:?} status {got:?}, want {want:?}, got {:?}",plan.fields,plan.names,String::from_utf8_lossy(&out));
        if i%32==0 {assert_eq!(call(&mut out[..want.len()-1]).unwrap(),-1,"short request {i} {:?} {:?}",plan.fields,plan.names);}
        count[body]+=1;
    }
    let mut invalid=0;
    for byte in 128..=255u8 {
        for part in 0..3 {
            let mut fields:[&[u8];3]=[b"";3];
            let bad=[byte];
            fields[part]=&bad;
            let rc=k::web_mutation_request(fields[0],fields[1],fields[2],&[fields[2].len() as u32],1,&mut [0;128],&mut [0;512]).unwrap();
            assert_eq!(rc,-2,"invalid field {part} byte {byte}");
            invalid+=1;
        }
    }
    println!("{} {} {invalid}",count[0],count[1]);
}
