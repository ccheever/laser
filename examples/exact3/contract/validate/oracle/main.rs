include!("fixture.rs");
fn main() {
    let (f,e,p)=read_only_plan_with_injected_store();
    let mut r=validate_plan(&f,&e,&p);
    r.verdicts.push(BodyVerdict::Unknown{body:"u".into(),reason:String::new()});
    r.verdicts.push(BodyVerdict::Validated{body:"v".into(),instructions:0,dag_nodes:0});
    for v in r.verdicts {
        let k=match v {BodyVerdict::Validated{..}=>0,BodyVerdict::Mismatch{..}=>1,_=>2};
        let one=contract_validate::PlanValidationReport{verdicts:vec![v]};
        println!("{} {} {}",k,!one.mismatches().is_empty(),one.require_all_validated().is_err());
    }
}
