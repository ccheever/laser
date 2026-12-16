//! @ref LLP 0043.026.002#final-trial-contract — a screen can complete,
//! fail a case, or run out of evidence. Preserve the default report.
use super::{LASER, Trial};

const HARNESS: &str = r#"
const a=require('node:assert/strict')
const {spawnSync}=require('node:child_process')
const tool=process.argv[2]
function run(args,code,env=process.env){
    const p=spawnSync(tool,args,{encoding:'utf8',env})
    a.equal(p.status,code,JSON.stringify(p))
    return p
}
function report(args,code,env){
    const p=run(['test',...args,'--json'],code,env)
    a.equal(p.stderr,'')
    const r=JSON.parse(p.stdout)
    a.equal(r.ok,code===0)
    a.equal(r.failed,r.failures.length)
    a.equal(r.entry_errors,r.entries.filter(e=>e.status!=='complete').length)
    return r
}
const noTools={...process.env,PATH:process.cwd()}
const modes=['native-o3','native-asan-ubsan','pilot']
"#;

#[test]
fn run_one_arm_on_an_import_and_compare_failure_reports() {
    let t = Trial::new("arm-selection");
    t.write(
        "provider.lsrk",
        "pub fn test_helper()->bool:\n  return false\n",
    );
    t.write(
        "app.lsrk",
        r#"from "provider.lsrk" import test_helper
pub fn test_flag()->bool:
  return test_helper()
pub fn test_count()->i64:
  return 0
fn add(x:u32)->u32:
  return x+1
pub fn test_over()->u32:
  return add(x:4294967295)
"#,
    );
    t.write("check.cjs",&format!("{HARNESS}{}",r#"
const full=report(['app.lsrk'],1)
a.deepEqual(full.arms,modes)
a.equal(full.test_report_version,2)
a.deepEqual(full.failures[0],{test:'test_flag',path:'app.lsrk',pilot:'Ok(0)','native-o3':'test_flag 0 0','native-asan-ubsan':'test_flag 0 0',o3_success:true,checked_success:true})
a.equal(full.failed,2)
const overflow=full.failures[1]
a.equal(overflow.o3_success,false)
a.equal(overflow.checked_success,false)
for(const arm of modes.slice(0,2))a.equal(overflow[arm+'_status'],'LASER_TRAP_OVERFLOW')
for(const arm of modes){
    const r=report(['app.lsrk','--arm',arm],1,arm==='pilot'?noTools:process.env)
    a.equal(r.test_report_version,3)
    a.equal(r.comparison,false)
    a.equal(r.requested_arm,arm)
    a.deepEqual(r.arms,[arm])
    a.equal('pilot_fuel' in r,arm==='pilot')
    a.equal('native_timeout_ms' in r,arm!=='pilot')
    a.equal(r.passed,1)
    a.deepEqual(r.entries[0],{...full.entries[0],attempted_arms:[arm],completed_arms:[arm]})
    a.deepEqual(r.failures,full.failures.map(f=>{
        const row={test:f.test,path:f.path,[arm]:f[arm]}
        if(arm+'_status' in f)row[arm+'_status']=f[arm+'_status']
        return row
    }))
}
const msg=run(['test','--arm=pilot','app.lsrk'],1,noTools).stdout
a.match(msg,/pilot test app.lsrk/)
a.doesNotMatch(msg,/parity|native|arm1/i)
const lost=report(['--arm=native-o3','app.lsrk'],3,noTools)
a.deepEqual(lost.arms,[])
a.equal(lost.passed+lost.failed,0)
a.equal(lost.entries[0].status,'invalidated')
a.deepEqual(lost.entries[0].attempted_arms,['native-o3'])
a.deepEqual(lost.entries[0].completed_arms,[])
"#));
    t.run("node", &["check.cjs", LASER], true);
}

#[test]
fn incomplete_screens_keep_answers_and_precede_semantic_failures() {
    let t = Trial::new("arm-coverage");
    t.write("loop.lsrk","pub fn test_first()->bool:\n  return true\npub fn test_long()->bool:\n  facets fuel\n  var toggle=false\n  while true:\n    toggle=not toggle\n  return toggle\npub fn test_last()->bool:\n  return true\n");
    t.write("next.lsrk", "pub fn test_next()->bool:\n  return false\n");
    t.write("check.cjs",&format!("{HARNESS}{}",r#"
const r=report(['--pilot-fuel=20','loop.lsrk','next.lsrk','--arm=pilot'],3,noTools)
a.deepEqual(r.arms,[])
a.equal(r.passed,2)
a.equal(r.failed,2)
a.equal(r.entry_errors,1)
a.equal(r.fuel_exhausted,1)
a.match(r.failures[0].pilot,/FuelExhausted/)
a.deepEqual(r.entries.map(e=>e.status),['exhausted','complete'])
a.deepEqual(r.entries.map(e=>e.completed_arms),[[],['pilot']])
a.deepEqual(r.entries[0].tests.map(t=>t.status),['passed','failed','passed'])
a.match(run(['test','loop.lsrk','--arm=pilot','--pilot-fuel=20'],3,noTools).stdout,/incomplete.*exhausted/)
const m=report(['missing.lsrk','next.lsrk','--arm=pilot'],3,noTools)
a.deepEqual(m.arms,[])
a.equal(m.failed,1)
a.equal(m.entries[0].status,'rejected')
a.deepEqual(m.entries[0].attempted_arms,[])
const n=report(['loop.lsrk','next.lsrk','--arm=native-asan-ubsan','--native-timeout-ms=1000'],3)
a.equal(n.entries[0].status,'invalidated')
a.match(n.entries[0].error,/native test timeout/)
a.deepEqual(n.arms,[])
a.equal(n.failed,1)
a.equal(n.passed,0)
a.deepEqual(n.entries[1].completed_arms,["native-asan-ubsan"])
for(const opts of [['--arm'],['--arm='],['--arm=all'],['--arm=pilot','--std-dir=.','--std-dir=.'],['--arm=pilot','--target=wasm32'],['--arm','other'],['--arm','pilot','--arm=pilot'],['--arm=pilot','--native-timeout-ms=3'],['--pilot-fuel','2','--arm=native-o3']]){
    const p=run(['test','next.lsrk',...opts],2,noTools)
    a.equal(p.stdout,'')
}
run(['check','next.lsrk','--arm=pilot'],2)
"#));
    t.run("node", &["check.cjs", LASER], true);
}

#[test]
fn banners_identify_the_ir_even_when_the_interface_does_not_change() {
    let t = Trial::new("body-identity");
    let build = |n, hit| {
        t.write(
            "limit.lsrk",
            &format!(
                "@export_abi\npub fn limit(x:u32) -> u32:\n  if x>{n}: return {n}\n  return x\n"
            ),
        );
        let json = t.run(
            LASER,
            &[
                "build",
                "limit.lsrk",
                "--release",
                "--lean",
                "--emit-abi",
                "abi",
                "--json",
            ],
            true,
        );
        assert!(json.contains(&format!("\"cache_hit\":{hit},")), "{json}");
        let hash = |key: &str| {
            let start = format!("\"{key}\":\"");
            let s = json
                .split_once(&start)
                .unwrap()
                .1
                .split('"')
                .next()
                .unwrap();
            assert_eq!(s.len(), 64);
            s.to_owned()
        };
        let public = hash("lsri_hash");
        let ir = hash("ir_hash");
        for ext in ["c", "h", "rs"] {
            let body = std::fs::read_to_string(t.0.join(format!("abi/limit.{ext}"))).unwrap();
            let banner = body.lines().find(|l| l.contains("provenance:")).unwrap();
            assert!(
                banner.contains(&format!("ir_hash={ir}, lsri_hash={public}")),
                "{banner}"
            );
        }
        (public, ir)
    };
    let first = build(40, false);
    let second = build(41, false);
    assert_eq!(first.0, second.0);
    assert_ne!(first.1, second.1);
    assert_eq!(build(40, true), first);
}

#[test]
fn inline_and_dependency_banners_follow_each_owning_module() {
    let t = Trial::new("module-banners");
    let provider = |n| {
        t.write(
            "dep.lsrk",
            &format!("pub fn add(x:u32) -> u32:\n  return x+%{n}\n"),
        )
    };
    provider(1);
    let text = |path: &str| std::fs::read_to_string(t.0.join(path)).unwrap();
    for mode in ["--lean", "--tier1-only"] {
        let log = t.run(
            LASER,
            &[
                "build",
                "dep.lsrk",
                mode,
                "--emit-inline-header",
                "inline.h",
                "--json",
            ],
            true,
        );
        let ir = log
            .split_once("\"ir_hash\":\"")
            .unwrap()
            .1
            .split('"')
            .next()
            .unwrap();
        assert!(text("inline.h").contains(&format!("ir_hash={ir},")));
    }
    t.write("entry.lsrk","from \"dep.lsrk\" import add\n@export_abi\npub fn answer(x:u32) -> u32:\n  return add(x)\n");
    let build = || {
        t.run(
            LASER,
            &[
                "build",
                "entry.lsrk",
                "--lean",
                "--emit-abi",
                "out",
                "--json",
            ],
            true,
        );
        ["out/dep.c", "out/entry.c"].map(|p| text(p).lines().nth(1).unwrap().to_owned())
    };
    let a = build();
    assert_eq!(build(), a);
    provider(2);
    let b = build();
    assert_ne!(a[0], b[0]);
    assert_eq!(a[1], b[1]);
}
