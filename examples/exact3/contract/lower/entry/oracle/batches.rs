include!("abi/batches.rs");
type Plan=();
type Sites=();
type LowerCx=();
const MAX_REFUSALS: usize=20;
#[derive(Clone,Debug,PartialEq)]
struct Span {source_id:u32,line:u32,col:u32,end_col:u32}
#[derive(Clone,Debug,PartialEq)]
struct LowerError {id:&'static str, message:String, span:Span}
mod theme {
    pub(super) fn shown_errors(_: &(), e:Vec<super::LowerError>)->Vec<super::LowerError> {e}
}
include!("stock.rs");
fn main() {
    let count:usize=std::env::args().nth(1).unwrap().parse().unwrap();
    let mut x=0x3049832cf0aebd23_u64;
    let mut n=0;
    for i in 0..count {
        x=x.wrapping_mul(6364136223846793005).wrapping_add(1);
        let built=x>>63==0;
        let mut groups:[Vec<LowerError>;3]=Default::default();
        for g in 0..3 {
            if built && g==1 {continue;}
            for j in 0..(if i%101==0 {23} else {(x>>(g*3)) as usize%4}) {
                let v=if j%3==2 {j-1} else {j};
                let id=["", "issue", "☃", "\0", "in\nline"][(v+x as usize%5)%5];
                let message=match (i+v)%13 {
                    0=>format!("({{[{}]}})\r\n{}",x>>8,(x as u8) as char),
                    1 if i<256=>"z".repeat(65535),
                    2=>format!("{g}\0{}",x as u32),
                    3=>String::new(),
                    _=>format!("⚠{v}"),
                };
                let span=Span{source_id:(x>>8) as u32,line: if i%7==0 {u32::MAX} else {v as u32},
                    col: if i%5==0 {g as u32} else {1}, end_col:(j+g) as u32};
                groups[g].push(LowerError{id,message,span});
            }
        }
        let [a,b,c]=&groups;
        let expected=finish_lower_result(&(),if built {Ok(((),None))} else {Err(b.clone())},a.clone(),c.clone());
        let (aa,ar)=pack(a);
        let (bb,br)=pack(b);
        let (cc,cr)=pack(c);
        let mut order=[u64::MAX;20];
        let code=cl_entry_batches(built,&aa,&ar,&bb,&br,&cc,&cr,&mut order).unwrap();
        let actual=match code>>32 {
            0 if code==0=>Ok(((),None)),
            1=>Err(order[..code as u32 as usize].iter().map(|&p|groups[(p>>32) as usize][p as u32 as usize].clone()).collect()),
            _=>panic!("input {i} {groups:?}"),
        };
        assert_eq!(expected,actual,"input {i} {built} {groups:?}");
        if expected.is_err() {n+=1;}
        let byte=[i as u8];
        let invalid=[0,1,1,1,0,0,0,0,0];
        let code=cl_entry_batches(true,&byte,&invalid,&[],&[],&[],&[],&mut order).unwrap();
        assert_eq!(code,if std::str::from_utf8(&byte).is_err(){u64::MAX}else{4294967297},"{byte:?}");
    }
    println!("batches {count}, refusals {n}, byte probes {count}");
}
