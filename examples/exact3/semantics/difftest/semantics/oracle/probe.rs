#![allow(dead_code,unused_imports)]
mod bindings {include!("abi/unit.rs");}
use bindings::ffi as dt_ffi;
mod rng;
use rng::Rng;
use contract_syntax::{Expr,BinOp,Span};
static SKIP:std::sync::OnceLock<String>=std::sync::OnceLock::new();
fn skip(name:&str)->bool {SKIP.get().is_some_and(|x|x==name)}
fn hex(s:&[u8])->String{let mut out=String::from("x");for b in s{out.push_str(&format!("{b:02x}"));}out}
fn normalized(a:f64)->u64{stock::canon(a)}
fn main(){
    SKIP.set(std::env::args().nth(1).unwrap_or_default()).unwrap();
    let mut random=Rng::new(0x795605);
    let s=Span::at(5,6,9,1);
    let x=||Box::new(Expr::None(s));
    let variants=[Expr::None(s),Expr::Number(1.0,s),Expr::Str("x".into(),s),Expr::Bool(false,s),
        Expr::Template(vec![],s),Expr::Member(x(),"a".into(),s),Expr::Call("f".into(),vec![],s),
        Expr::Call("f".into(),vec![*x()],s),Expr::RecordUpdate{base:x(),fields:vec![],span:s},
        Expr::RecordUpdate{base:x(),fields:vec![*x()],span:s},Expr::Binary(BinOp::Eq,x(),x(),s),
        Expr::Binary(BinOp::Ne,x(),x(),s),Expr::Binary(BinOp::Add,x(),x(),s)];
    for e in &variants {
        let (tag,n)=adapt::dt_expr(e);
        for k in KINDS {
            for role in [Role::Plain,Role::Cond,Role::HostArg]{
                let y=stock::applies(k,e,role);
                assert_eq!(adapt::applies(k,e,role),y,"{k:?} {tag}");
                println!("T {} {tag} {} {n} {y}",k as u32,role as u32);
            }
        }
        for seed in 0..12 {
            let mut a=Rng::new(seed);
            let mut b=a.clone();
            let y=stock::other_literal(e,&mut a);
            let z=adapt::other_literal(e,&mut b);
            assert_eq!(format!("{z:?}"),format!("{y:?}"));
            assert_eq!((z.span().line,z.span().col,b.0),(5,6,a.0));
            println!("L {seed} {tag} {} {}",adapt::dt_expr(&y).0,a.0);
        }
    }
    let mut d=stock::Digest::default();
    let mut k=adapt::Digest::default();
    assert_eq!((k.0,k.1),(d.0,d.1));
    let mut total=0usize;
    for i in 0..1_000_000 {
        let seed=if i<2 {u64::MAX-i} else {random.next_u64()};
        let mut a=Rng::new(seed);
        let mut b=a.clone();
        let x=stock::operand(&mut a);
        let got=adapt::operand(&mut b);
        assert_eq!((normalized(got),b.0),(normalized(x),a.0),"operand {seed}");
        let (l,r)=stock::pair(&mut a);
        let (p,q)=adapt::pair(&mut b);
        assert_eq!((normalized(p),normalized(q),b.0),(normalized(l),normalized(r),a.0),"pair {seed}");
        let n=stock::natural(&mut a);
        assert_eq!((adapt::natural(&mut b),b.0),(n,a.0),"natural {seed}");
        assert_eq!(adapt::canon(x),normalized(x));
        if i<768 {println!("R {seed} {} {} {} {n} {}",normalized(x),normalized(l),normalized(r),a.0);}
        let mut bytes=Vec::new();
        for _ in 0..(i%31) {bytes.push(random.below(256) as u8);}
        let (u,v)=(d.0,d.1);
        d.add(&bytes); k.add(&bytes);
        let expected=d.hex();
        assert_eq!((k.0,k.1,k.hex()),(d.0,d.1,expected.clone()),"{i}: {bytes:?}");
        if i<33 {println!("D {u} {v} {} {} {} {expected}",hex(&bytes),d.0,d.1);}
        let mut lines=Vec::new();
        for _ in 0..random.below(8){
            let mut line=random.pick(&["", "#case ", "#case","#case a", "#case b", "#case 0","t","💡"," #case ","\0"]).to_string();
            if random.chance(1,4){line.push(char::from(random.below(256) as u8));}
            lines.push(line);
        }
        let count=(random.below(4)+1) as usize;
        let y=stock::split(lines.clone(),&vec![();count],"t");
        let z=adapt::split(lines.clone(),&vec![();count],"t");
        assert_eq!(z,y,"{lines:?} {count}");
        if i<100 {
            let actual=match &y {Ok(v)=>v.len(),Err(s)=>s.split_whitespace().last().unwrap().parse().unwrap()};
            let exact=stock::split(lines.clone(),&vec![();actual],"t").unwrap();
            let mut ids=vec![0;lines.len()];
            let mut at=lines.len();
            for (j,group) in exact.iter().enumerate().rev(){
                for _ in group {at-=1;ids[at]=j+1;}
                at-=1;
            }
            println!("S {count} {actual} {} | {}",lines.iter().map(|s|hex(s.as_bytes())).collect::<Vec<_>>().join(" "),ids.iter().map(usize::to_string).collect::<Vec<_>>().join(" "));
        }
        total+=1;
    }
    println!("COUNT {total}");
}
