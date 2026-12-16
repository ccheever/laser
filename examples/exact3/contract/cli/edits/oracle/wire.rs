use contract::{DiagnosticFix,FixApplicability::*,FileReplacement,TextReplacement,CheckReport};
use contract_types::HoleInfo;
use serde_json::json;

fn main(){
    let fix=DiagnosticFix{title:"big".into(),applicability:MachineApplicable,files:vec![FileReplacement{
        file:"a".into(),revision:"r".into(),replacements:vec![TextReplacement{start:0,end:usize::MAX,text:String::new()}]}]};
    println!("{}",json!(["fix","big",0,[["a","r",[[0,usize::MAX,""]]]],fix.to_json_value().to_string()]));
    for (i,s) in ["","abc","é","\"\n\r\t\\","\x08\x0c\x1f\0","🌟","a/b","`a","<A>"].iter().enumerate(){
        println!("{}",json!(["quote",s,serde_json::to_string(s).unwrap()]));
        for n in 0..3{
            let tag=[MachineApplicable,PossiblyWrong,None][n];
            let mut items=vec![];
            let files=(0..n).map(|j|{
                let text=format!("{s}{j}");
                let name=format!("{j}.contract");
                let reps:Vec<_>=(0..(i+j)%4).map(|q|TextReplacement{start:q,end:q+100,text:text.clone()}).collect();
                items.push(json!([name,"abc",reps.iter().map(|r|(r.start,r.end,&r.text)).collect::<Vec<_>>()]));
                FileReplacement{file:name,revision:"abc".into(),replacements:reps}
            }).collect();
            let f=DiagnosticFix{applicability:tag,title:s.to_string(),files};
            println!("{}",json!(["fix",s,n,items,f.to_json_value().to_string()]));
        }
        let info=HoleInfo{context:s.to_string(),expected:"type".into(),in_scope:(0..i%3).map(|j|(format!("x{j}"),s.to_string())).collect(),candidates:(0..(i+1)%3).map(|j|format!("x{j}")).collect()};
        println!("{}",json!(["hole",s,info.expected,info.in_scope,info.candidates,contract::edits::hole_info_json(&info).to_string()]));
        let report=CheckReport{file:s.to_string(),ok:i%2==0,diagnostics:vec![],files:Default::default()};
        println!("{}",json!(["report",s,report.ok,report.to_json_value().to_string()]));
    }
}
