#![allow(dead_code, unused_imports)]
use exact_core_plan::AdmissionSite;
use exact_diag::{Applicability, Fix};
use exact_macos::{build::PresentationFailure, MacosAdmissionRefusal};
use exact_op::Outcome;
use exact_plan::{BindingsId, HandlersId, NodesId, ResourcesId, StrId};
use std::{collections::BTreeSet, path::Path};
mod bridge { pub mod library { include!(env!("XCLI_BINDINGS")); } }
mod parse;
mod original_admit;
mod projected_admit;
mod stock {
    use super::*;
    use original_admit as admit;
    include!("presentation_body.rs");
    pub fn run(cwd:&Path,f:PresentationFailure)->Outcome {macos_build_refusal(cwd,f)}
}
mod projected {
    use super::*;
    use projected_admit as admit;
    include!("presentation_body.rs");
    pub fn run(cwd:&Path,f:PresentationFailure)->Outcome {macos_build_refusal(cwd,f)}
}
fn compile(cwd:&Path)->(exact_plan::Plan,contract::SourceMap) {
    let contract::PortCompiled::Ordinary(plan,map) = contract::CompileSession::new()
        .compile_path_ported(&cwd.join("app.contract")).unwrap() else { panic!("plan") };
    (plan,map)
}
fn compare(cwd:&Path, case:&str) {
    let (plan,_) = compile(cwd);
    let ctx = ();
    let mut refusals=exact_macos::admit_plan(&plan,cwd,false).err().unwrap_or_default();
    let mut output=|label:&str,_:&(),key:Option<&str>,sites:BTreeSet<AdmissionSite>|{
        refusals.push(MacosAdmissionRefusal {
            message:format!("{} {} λ",case,label),
            key:key.map(str::to_owned),
            guidance:key.map(|_|"retry".into()),
            sites,
        });
    };
    // INSERT SITE CASES
    let failure=||{
        let (plan,map)=compile(cwd);
        PresentationFailure {plan,map,refusals:refusals.clone()}
    };
    let expected=stock::run(cwd,failure());
    let actual=projected::run(cwd,failure());
    assert_eq!(actual.text,expected.text,"{case}");
    assert_eq!(actual.findings,expected.findings,"{case}");
    assert_eq!(actual.findings.len(),refusals.len());
    println!("{} {}",refusals.len(),actual.findings.iter().filter(|x|x.range.is_some()).count());
}
fn main(){
    for name in ["bindings","commands","modules","locale","svg"] {
        compare(&Path::new("fixtures").join(name),name);
    }
}
