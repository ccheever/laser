use contract::{CheckReport,CheckDiagnostic,CompileError,DiagnosticFix,FileReplacement,TextReplacement,FixApplicability::*};
use contract::edits::{apply_machine_fixes,sha256_revision};
use serde_json::json;
use std::fs;
fn main(){
    let paths=["a.contract","b.contract","é.contract"];
    for mode in 0..12{
        for file in paths {fs::write(file,"abc").unwrap();}
        let mut items=vec![];
        let mut fixes=vec![];
        let rows=match mode {
            0=>vec![],
            1=>vec![2],
            2=>vec![1,0],
            3=>vec![1,0,1,2,0],
            _=>vec![2,1,2,1,0,1],
        };
        for (i,idx) in rows.into_iter().enumerate(){
            let file=paths[idx];
            let applicability=match mode{
                4=>PossiblyWrong,
                5=>None,
                6 if i%2==0=>PossiblyWrong,
                _=>MachineApplicable
            };
            let bad=match mode {7=>i==1,8=>i==3,9=>i==0,10=>i==4,_=>false};
            if mode==11 && idx==1 {let _=fs::remove_file(file);}
            let revision=sha256_revision(if bad{"old"}else{"abc"});
            let text=i.to_string();
            items.push((applicability as u32,idx,revision.clone(),text.clone()));
            fixes.push(DiagnosticFix{title:"test".into(),applicability,files:vec![FileReplacement{
                file:file.into(),revision,replacements:vec![TextReplacement{start:0,end:0,text}]}]});
        }
        let error=CompileError{pass:"type",id:"error".into(),message:String::new(),span:Default::default(),file:Option::None,related:Box::new([])};
        let report=CheckReport{file:"test".into(),ok:false,diagnostics:vec![CheckDiagnostic{error,hole:Option::None,fixes}],files:Default::default()};
        let result=apply_machine_fixes(&report);
        let texts=paths.map(|s|fs::read_to_string(s).ok());
        let detail=fs::read_to_string(paths[1]).err().map(|e|e.to_string());
        println!("{}",json!([paths,items,result,texts,detail]));
        for file in paths {let _=fs::remove_file(file);}
    }
}
