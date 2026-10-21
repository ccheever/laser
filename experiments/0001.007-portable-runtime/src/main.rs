mod bytecode;
mod engines;
use engines::Arm;
use serde_json::{json,Value};
use std::{fs, time::Instant};
use wasmi::{Config, Engine, CompilationMode};
const KINDS:[&str;4]=["kernel","reducer","heavy","batch"];
const N:i32=4096;
const ARMS:[&str;5]=["native","wasmi","wasmi-clang","bytecode","quickjs"];

#[inline(never)]
pub fn capability(value:i32,count:i32)->i32 {
    std::hint::black_box(value).checked_mul(3).unwrap().checked_add(std::hint::black_box(count)).unwrap()
}
fn read_json(path:&str)->Value { serde_json::from_slice(&fs::read(path).unwrap()).unwrap() }
fn emit(value:Value) { println!("{value}"); }
fn engine()->Engine {
    let mut config=Config::default();
    config.compilation_mode(CompilationMode::Eager);
    Engine::new(&config)
}
fn check_fixture(arm:&Arm,result:i32,fixture:&Value) {
    assert_eq!(result,fixture["result"].as_i64().unwrap() as i32);
    assert_eq!(serde_json::to_value(arm.state().as_slice()).unwrap(),fixture["state"]);
    assert_eq!(arm.calls(),fixture["calls"].as_u64().unwrap());
}

// @ref LLP 0001.007#5-reload-at-an-explicit-state-boundary — only designated state crosses a generation commit.
struct Slot { arm:Arm, generation:u64, schema:u32, api:u32 }
impl Slot {
    fn replace(&mut self,name:&str,version:i32,schema:u32,api:u32,engine:&Engine)->Result<(),String> {
        if schema!=self.schema || api!=self.api { return Err("schema/API mismatch".into()); }
        let (mut candidate,_,_)=Arm::try_prepare(name,version,engine)?;
        let state=self.arm.state();
        candidate.set_state(&state);
        self.arm=candidate;
        self.generation+=1;
        Ok(())
    }
    fn callback(&mut self,token:u64)->Result<i32,&'static str> {
        if token!=self.generation { return Err("stale generation"); }
        Ok(self.arm.run(0,1,1))
    }
}
fn correctness(engine:&Engine) {
    let fixtures=read_json("generated/fixtures.json");
    let reload=read_json("generated/reload-fixture.json");
    let b=fs::read("generated/kernel-v1.fbc").unwrap();
    emit(json!({"type":"adversarial_bytecode","tests":bytecode::adversarial(&b)}));
    for name in ARMS {
        for version in [1,2] {
            let (mut arm,_,_)=Arm::prepare(name,version,engine);
            for seed in [1,1007,65521] {
                for (kind,label) in KINDS.iter().enumerate() {
                    arm.reset();
                    let value=arm.run(kind,seed,N);
                    check_fixture(&arm,value,&fixtures[format!("{label}/{seed}/{version}")]);
                }
            }
        }
        let (mut arm,_,_)=Arm::prepare(name,1,engine);
        arm.traps();
        arm.reset(); arm.run(1,1007,N);
        let state=arm.state();
        let mut slot=Slot {arm,generation:1,schema:1,api:1};
        for (schema,api) in [(2,1),(1,2)] {
            assert!(slot.replace(name,2,schema,api,engine).is_err());
            assert_eq!(slot.generation,1);
            assert_eq!(slot.arm.state(),state);
            assert!(slot.callback(1).is_ok());
        }
        if name!="native" {
            assert!(slot.replace(name,99,1,1,engine).is_err());
            assert_eq!(slot.generation,1);
            assert_eq!(slot.arm.state(),state);
            assert!(slot.callback(1).is_ok());
        }
        let start=Instant::now();
        slot.replace(name,2,1,1,engine).unwrap();
        let pause=start.elapsed().as_nanos();
        assert_eq!(slot.arm.state(),state);
        assert!(slot.callback(1).is_err());
        slot.arm.clear_calls();
        let value=slot.arm.run(1,65521,N);
        check_fixture(&slot.arm,value,&reload);
        emit(json!({"type":"correctness","arm":name,"fixture_cases":24,
            "overflow_add_mul":true,"bounds":true,"replacement_preserved_state":true,
            "schema_and_api_refusal_old_callable":true,"invalid_candidate_old_callable":name!="native","stale_callback_rejected":true,
            "replacement_smoke_ns":pause,"policy":"shared host generation/schema policy"}));
    }
}
fn main() {
    if std::env::args().any(|a|a=="--generate") {
        for version in [1,2] {
            let bytes=wat::parse_file(format!("generated/v{version}.wat")).unwrap();
            fs::write(format!("generated/v{version}.wasm"),bytes).unwrap();
        }
        let malformed=fs::read("generated/v1.wasm").unwrap();
        fs::create_dir_all("generated/adversarial").unwrap();
        for suffix in ["","-clang"] {
            fs::write(format!("generated/adversarial/v99{suffix}.wasm"),&malformed[..malformed.len()/2]).unwrap();
        }
        return;
    }
    let engine=engine();
    if let Some(name)=std::env::args().nth(1) {
        let (mut arm,validation,instantiate)=Arm::prepare(&name,1,&engine);
        let start=Instant::now(); arm.reset(); let value=arm.run(0,1007,N);
        emit(json!({"type":"process_first","arm":name,"result":value,
            "validation_ns":validation,"instantiate_ns":instantiate,"first_ns":start.elapsed().as_nanos()}));
        return;
    }
    correctness(&engine);
    let fixtures=read_json("generated/fixtures.json");
    // @ref LLP 0001.007#6-experiment-and-decision-method — prepare outside steady samples; reset and invoke inside each timed sample.
    let mut prepared:Vec<Arm>=ARMS.iter().map(|name|Arm::prepare(name,1,&engine).0).collect();
    for arm in &mut prepared {
        for _ in 0..5 { for kind in 0..4 {arm.reset(); std::hint::black_box(arm.run(kind,1007,N));} }
    }
    let mut random=1007u64;
    let mut next=|| {random^=random<<13;random^=random>>7;random^=random<<17;random};
    for sample in 0..30 {
        let mut order:Vec<usize>=(0..ARMS.len()*4).collect();
        for i in (1..order.len()).rev() {let j=(next() as usize)%(i+1);order.swap(i,j);}
        for (position,id) in order.into_iter().enumerate() {
            let ai=id/4; let kind=id%4;
            let arm=&mut prepared[ai];
            let seed=[1,1007,65521][sample%3];
            let start=Instant::now();arm.reset();let result=arm.run(kind,seed,N);
            let duration=start.elapsed().as_nanos();
            check_fixture(arm,result,&fixtures[format!("{}/{seed}/1",KINDS[kind])]);
            emit(json!({"type":"steady","sample":sample,"position":position,
                "arm":ARMS[ai],"workload":KINDS[kind],"seed":seed,"n":N,
                "duration_ns":duration,"result":result,"host_calls":arm.calls()}));
        }
        let mut order:Vec<usize>=(0..ARMS.len()).collect();
        for i in (1..order.len()).rev() {let j=(next() as usize)%(i+1);order.swap(i,j);}
        for ai in order {
            let start=Instant::now();
            let (mut arm,validation,instantiate)=Arm::prepare(ARMS[ai],1,&engine);
            let load=start.elapsed().as_nanos();
            let start=Instant::now();arm.reset();let result=arm.run(0,1007,N);
            let first=start.elapsed().as_nanos();
            emit(json!({"type":"preparation","arm":ARMS[ai],"sample":sample,
                "validation_load_ns":validation,"instantiate_ns":instantiate,
                "prepare_total_ns":load,"first_call_ns":first,"result":result}));
            arm.reset(); arm.run(1,1007,N);
            let mut slot=Slot {arm,generation:1,schema:1,api:1};
            let start=Instant::now();slot.replace(ARMS[ai],2,1,1,&engine).unwrap();
            let pause=start.elapsed().as_nanos();
            emit(json!({"type":"replacement","sample":sample,"arm":ARMS[ai],
                "pause_ns":pause,"state_bytes":256,"generation":slot.generation}));
        }
    }
    let status=fs::read_to_string("/proc/self/status").unwrap_or_default();
    emit(json!({"type":"process_memory","status":status.lines().filter(|l| l.starts_with("VmHWM:")||l.starts_with("VmRSS:")).collect::<Vec<_>>(),
        "attribution":"combined runner process; coarse high-water mark, not per-engine RSS"}));
}
