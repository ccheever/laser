use contract_lower::{LowerError, Profile, Sites, ComponentTier};
use contract_analyze::Analysis;
use contract_types::Checked;
use exact_plan::Plan;
use sha2::{Digest,Sha256};
use std::io::Write;
use std::path::Path;

fn emit(kind: &str, value: &str) {
    let path=std::env::var_os("ENTRY_HARVEST").unwrap();
    let mut f=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
    let thread=std::thread::current();
    writeln!(f,"{}\t{kind}\t{value}",thread.name().unwrap()).unwrap();
}

pub fn input(text:&str) -> &str {
    emit("input",&format!("{text:?}"));
    text
}

type Output = Result<(Plan,Option<Sites>),Vec<LowerError>>;
fn diagnostics(errors:&[LowerError]) -> String {
    format!("{errors:?}")
}
fn outcome(plan:&Plan)->String {
    format!("{:x}",Sha256::digest(plan.encode()))
}

fn observe(inline:bool,c:&Checked<'_>,a:&Analysis,root:Option<&Path>,mapped:bool,p:Profile,
           mut w:Option<&mut Vec<LowerError>>) -> Output {
    let answer=if inline {
        contract_lower::lower_all_inline(c,a,root,mapped,p,w.as_deref_mut())
    } else {
        contract_lower::lower_all(c,a,root,mapped,p,w.as_deref_mut())
    };
    let value=match &answer {
        Ok((plan,sites))=>format!("{} {}",outcome(plan),sites.is_some()),
        Err(errors)=>diagnostics(errors),
    };
    emit("lower",&format!("{inline} {mapped} {p:?} {value} {w:?}"));
    answer
}

pub fn lower_all(c:&Checked<'_>,a:&Analysis,root:Option<&Path>,mapped:bool,p:Profile,
                 w:Option<&mut Vec<LowerError>>)->Output {
    observe(false,c,a,root,mapped,p,w)
}
pub fn lower_all_inline(c:&Checked<'_>,a:&Analysis,root:Option<&Path>,mapped:bool,p:Profile,
                        w:Option<&mut Vec<LowerError>>)->Output {
    observe(true,c,a,root,mapped,p,w)
}
pub fn lower_at_tier(c:&Checked<'_>,a:&Analysis,root:Option<&Path>,tier:ComponentTier)
    ->Result<Plan,LowerError> {
    let answer=contract_lower::lower_at_tier(c,a,root,tier);
    let value=match &answer { Ok(plan)=>outcome(plan),Err(e)=>format!("{e:?}") };
    emit("tier",&format!("{tier:?} {value}"));
    answer
}
