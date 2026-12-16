use contract_syntax::{Span,Expr};
struct CompileError {id:String,span:Span,index:usize}
mod cli_k{include!("abi/paragraph.rs");}
include!("original_paragraph.rs");
include!("para_adapter.rs");

fn main(){
    let limit=std::env::args().nth(1).map(|s|s.parse::<usize>().unwrap());
    let mut seed=812u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed>>8};
    let words=["relative","timer","countdown","date-full","timers","countdow","relativ","時","timer!","","other"];
    let span=Span::default();
    let var=||Expr::Ident("v".into(),span);
    let string=|i:usize|Expr::Str(words[i%words.len()].into(),span);
    for i in 0..limit.unwrap_or(48){
        let mut e=if i%12==11 {var()}else{string(i)};
        if i>=12 {for _ in 0..1+next()%4{
            let mut a=string(next()as usize);
            if next()%2==0 {std::mem::swap(&mut a,&mut e);}
            e=Expr::Ternary(Box::new(var()),Box::new(e),Box::new(a),span);
        }}
        let mut tape=vec![];
        snapshot_formats(&e,&mut tape);
        let want=live(&e);
        assert_eq!(cli_k::cli_snapshot_live(&tape).unwrap(),want);
        let errors=(0..i%10).map(|index|{
            let mut s=Span::at(next()%2,next()%2,next()%2,next()%2);
            let mut id=words[next()as usize%words.len()];
            if i%4==1 {s=span;id=["a","ab","a","ab","","時","aa","a","a"][index];}
            if i%4==2 {s=Span::at(1,2,(index/2%2)as u32,3);id="a";}
            CompileError{index,id:id.into(),span:s}
        }).collect::<Vec<_>>();
        let (r,t)=snapshot_issue_rows(&errors);
        let mut order=vec![77;errors.len()];
        let n=cli_k::cli_snapshot_issues(&r,&t,&mut order).unwrap();
        let expected=sorted(errors);
        assert_eq!(order[..usize::try_from(n).unwrap()],expected,"{i}");
        if limit.is_none(){
            let hex=|s:&[u8]|s.iter().map(|x|format!("{x:02x}")).collect::<String>();
            let nums=|s:&[u32]|s.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
            println!("{}\t{want}\t{}\t{}\t{}",hex(&tape),nums(&r),hex(&t),nums(&expected));
        }
    }
    if let Some(n)=limit{println!("{n}");}
}
