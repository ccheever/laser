use exact_core_engine::{CoreEngine, HostInputs};
use exact_engine_api::*;
use exact_plan::Plan;
use std::io::Write;
include!("fixtures.in");

#[test]
fn harvest() {
    let mut out = std::fs::File::create(std::env::var("ORIGIN_CAPTURE").unwrap()).unwrap();
    hook_vectors(&mut out);
    let plan = compile(DRAFT);
    let mut engine = CoreEngine::new(&plan, 3, host()).unwrap();
    writeln!(out,"clock 0 0 {} {} 0",engine.clock_to(0.) as u32, engine.now_ms().to_bits()).unwrap();
    engine.open("/").unwrap();
    let mut seed = 375u32;
    for _ in 0..16 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let dark = seed & 0x10000 != 0;
        writeln!(out,"dark {} {} {} {}", engine.platform_dark() as u8, dark as u8,
            engine.set_platform_dark(dark) as u8, engine.platform_dark() as u8).unwrap();
    }
    for t in [-0., -1., f64::INFINITY, f64::NEG_INFINITY, f64::NAN,
              9007199254740992., 4., 5., 12., 3.] {
        let start = engine.now_ms().to_bits();
        let verdict = engine.clock_to(t);
        writeln!(out,"clock 1 {} {} {} {}", t.to_bits(), verdict as u32,
            engine.now_ms().to_bits(), start).unwrap();
    }
}

fn hook_vectors(out: &mut std::fs::File) {
    use exact_plan::{SlotsId,Value};
    let mut engine = CoreEngine::new(compile(COUNT),1,host()).unwrap();
    let mut invoked = false;
    let ended = engine.apply_origin_writes(99,vec![],vec![],|| {invoked=true; vec![]});
    writeln!(out,"write 0 0 0 {} {}",ended as u32,invoked as u8).unwrap();
    engine.open("/").unwrap();
    engine.act_by_name("bump",&[]).unwrap();
    for (ticket,value,has_facts) in [(99,Value::str("not-a-number"),true),
        (100,Value::Number(2.),false),(101,Value::str("bad"),false)] {
        let valid = matches!(&value,Value::Number(_));
        invoked=false;
        let verdict=engine.apply_origin_writes(ticket,vec![(SlotsId(0),value)],vec![],|| {
            invoked=true;
            if has_facts {vec![(SlotsId(1),Value::Bool(true))]} else {vec![]}
        });
        writeln!(out,"write 1 {} {} {} {}",valid as u8,has_facts as u8,verdict as u32,invoked as u8).unwrap();
    }
    let mut account=CoreEngine::new_with_accounts(compile(ACCOUNT),2,host()).unwrap();
    account.open("/").unwrap();
    let seal=account.account_seal().unwrap().len();
    let calls=account.take_calls();
    let cap=&calls[0].capability;
    let payload=Value::record(vec![Value::str("signed-in"),Value::str("user-1"),Value::str("")]).to_bytes();
    for _ in 0..2 {
        let admitted=account.admits_reply(cap).err().unwrap_or(Verdict::Accepted);
        let mut saw=false;
        let result=account.deliver_recorded(cap,Reply::Called(Ok(payload.clone())),|_|saw=true);
        writeln!(out,"reply {} {} {} {} {}",seal,admitted as u32,saw as u8,result.is_ok() as u8,
            result.unwrap_or_else(|v|v) as u32).unwrap();
    }
    let mut draft=CoreEngine::new(compile(DRAFT),3,host()).unwrap();
    for (id,text) in [("draft",""),("draft","hello"),("missing","x")] {
        if text=="hello" {draft.open("/").unwrap();}
        let result=draft.type_from_host(id,text.into());
        let code=match result {Ok(None)=>7,Ok(Some(false))=>6,Ok(Some(true))=>10,Err(v)=>100+v as u32};
        writeln!(out,"field {} {} {}",draft.is_open() as u8,(id=="draft") as u8,code).unwrap();
    }
}
