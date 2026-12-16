use contract::{CheckReport,CheckDiagnostic,CompileError,DiagnosticFix,FileReplacement,TextReplacement,FixApplicability::*};
use contract::edits::{apply_machine_fixes,sha256_revision};
use serde_json::json;
use std::fs;

fn main() {
    let file="replace.contract";
    for applicability in [MachineApplicable, PossiblyWrong,None] {
        println!("{}",json!(["tag",applicability.as_str()]));
    }
    let samples=["", "a", "é😺b", "ABCDEF", "x\ny\r\n","abcdefghij"];
    let explicit=vec![
        vec![],vec![(0,0,"")],vec![(0,0,"+"),(0,0,"+"),(0,0,"-"),(0,0,"+")],
        vec![(3,4,"end"),(0,1,"X"),(0,1,"Y"),(0,1,"X"),(1,3,""),(1,2,"Y")],
        vec![(1,1,"a"),(1,1,"b"),(1,2,"x"),(0,1,"q"),(1,2,"x"),(2,2,"p")],
        vec![(0,1,"x"),(0,2,"y"),(2,5,"z"),(3,7,"q"),(2,6,"é"),(0,0,"p")],
        vec![(2,1,""),(6,6,"x"),(7,7,"z"),(0,20,"q")],
        vec![(0,2,"b"),(0,1,"a"),(1,3,"c"),(1,1,"z")],
    ];
    let mut seed=176542u32;
    for src in samples {
        let revision=sha256_revision(src);
        println!("{}",json!(["hash",src,revision]));
        for mut edits in explicit.iter().cloned().chain((0..4).map(|_|vec![(0,0,"?")])) {
            if edits==[(0,0,"?")] {
                edits.clear();
                for _ in 0..10 {
                    seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    edits.push(((seed%9) as usize,((seed>>12)%9) as usize,["","x","é","Z"][(seed>>30) as usize]));
                }
            }
            fs::write(file,src).unwrap();
            let replacements=edits.iter().map(|&(start,end,text)|TextReplacement{start,end,text:text.into()}).collect();
            let mut report=CheckReport{file:file.into(),ok:false,diagnostics:vec![],files:Default::default()};
            let flags:Vec<_>=(0..edits.len()+1).map(|i|u8::from(i%3==0)).collect();
            for (j,&flag) in flags.iter().enumerate(){
                let error=CompileError{pass:if flag==1{"warning"}else{"type"},id:"error".into(),message:String::new(),span:Default::default(),file:Option::None,related:Box::new([])};
                report.diagnostics.push(CheckDiagnostic{error,hole:Option::None,fixes:vec![]});
                assert_eq!(report.diagnostics.len(),j+1);
            }
            report.diagnostics[0].fixes.push(DiagnosticFix{title:"test".into(),applicability:MachineApplicable,files:vec![FileReplacement{file:file.into(),revision:revision.clone(),replacements}]});
            let count=apply_machine_fixes(&report).unwrap();
            println!("{}",json!(["batch",src,edits,count,fs::read_to_string(file).unwrap(),flags,report.error_count()]));
        }
    }
}
