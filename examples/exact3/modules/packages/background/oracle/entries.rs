// Compile the same probes against both crates in a single binary. The
// measured window excludes fixture construction and all result projection.
#[allow(dead_code)]
mod bridge;
use std::sync::atomic::{AtomicBool, Ordering};
static MEASURE: AtomicBool = AtomicBool::new(false);
static SKIP: AtomicBool = AtomicBool::new(false);

macro_rules! measured {
    ($call:expr) => {{
        MEASURE.store(true, Ordering::Relaxed);
        let answer = $call;
        MEASURE.store(false, Ordering::Relaxed);
        answer
    }};
}

macro_rules! probes {
    ($module:ident, $package:path) => {
        mod $module {
            use $package as pkg;
            use super::*;
            use exact_module_door::{Binding, CallOrigin, ModuleDoor, SessionGrants};
            use exact_module_doubles::{L1Reducer, ReducerInput, StepEnv};
            use exact_module_schema::Target;
            use pkg::{native::*, *};
            use serde_json::json;

            pub fn run(name: &str) {
                let budget = HeadlessWakeBudget { max_duration_ms: u64::MAX-1, max_items: 10 };
                let registration = SyncRegistration {
                    task_id:"t".into(), min_interval_ms:30000,
                    constraints:TaskConstraints{unmetered:true,charging:false,discretionary:true},
                };
                let mut h=NativeBackgroundHost::new(5,3,budget);
                h.register_sync("acct", registration.clone()).unwrap();
                let outcome=h.run_headless_wake("t",3,u64::MAX,None).unwrap();
                let mut door=ModuleDoor::new(5,3,Target::Ios,vec![schema()],Default::default(),false).unwrap();
                let mut coords=Default::default();
                let state=BackgroundReducer.initial_state();
                let event=ReducerInput::Call{request_id:42,operation:"registerSync".into(),
                    args:serde_json::from_value(json!({"taskId":"t"})).unwrap()};
                let env=StepEnv{now_ms:0,target:Target::Ios,provider:"default".into(),
                    grants:Default::default(),binding:Binding::Double};
                macro_rules! observe {
                    ($label:ident, $call:expr) => {
                        if name==stringify!($label) {
                            println!("{:?}",measured!($call));
                            return;
                        }
                    };
                }
                observe!(validate_sync_registration,validate_sync_registration(&SyncRegistration {task_id:String::new(), ..registration.clone()}));
                observe!(validate_redirect_chain,validate_redirect_chain(&SessionGrants::default(),&["https://example/"]));
                observe!(schema,schema());
                observe!(registered_sync_ids,registered_sync_ids(&json!({"syncTasks":{"t":{"minIntervalMs":42}}})));
                observe!(initial_state,BackgroundReducer.initial_state());
                observe!(step,BackgroundReducer.step(&state,&event,&env));
                observe!(default,HeadlessWakeBudget::default());
                if name=="new" {
                    let host=measured!(NativeBackgroundHost::new(7,1,budget));
                    println!("{:?}",host.session_id());
                    return;
                }
                observe!(session_id,h.session_id());
                observe!(generation,h.generation());
                observe!(is_destroyed,h.is_destroyed());
                observe!(scoped_task_id,h.scoped_task_id("t"));
                observe!(register_sync,h.register_sync("a",registration.clone()));
                observe!(unregister_sync,h.unregister_sync("t"));
                observe!(cancel_account_schedules,h.cancel_account_schedules("acct"));
                observe!(active_task_ids,h.active_task_ids());
                observe!(wake_history,h.wake_history());
                observe!(run_headless_wake,h.run_headless_wake("t",3,u64::MAX,None));
                if name=="destroy" {
                    measured!(h.destroy());
                    println!("{}",h.is_destroyed());
                    return;
                }
                observe!(take_resumed,h.take_resumed());
                observe!(call_through_door,h.call_through_door(&mut door,&mut coords,"acct","registerSync",Default::default(),1,CallOrigin::App));
                observe!(drain_woken,h.drain_woken(&mut door,&mut coords,vec![]));
                observe!(cancel_queued,h.cancel_queued(&mut door,&mut coords,7));
                observe!(destroy_through_door,h.destroy_through_door(&mut door,&mut coords));
                macro_rules! codec {
                    ($ty:ident, $value:expr) => {
                        if name==concat!("write_",stringify!($ty)) {
                            println!("{:?}",measured!(serde_json::to_string(&$value)).unwrap());
                            return;
                        }
                        if name==concat!("read_",stringify!($ty)) {
                            let data=serde_json::to_vec(&$value).unwrap();
                            println!("{:?}",measured!(serde_json::from_slice::<$ty>(&data)).unwrap());
                            return;
                        }
                    };
                }
                codec!(TaskConstraints,registration.constraints);
                codec!(SyncRegistration,registration);
                codec!(HeadlessWakeBudget,budget);
                codec!(WakeOutcome,outcome);
                codec!(AccountSchedule,AccountSchedule{account_id:"a".into(),registration});
                panic!("missing entry probe {name}");
            }
        }
    };
}
probes!(stock, exact_pkg_background);
probes!(adapter, crate::bridge);
fn main() {
    let mut args = std::env::args().skip(1);
    let name = args.next().unwrap();
    match args.next().unwrap().as_str() {
        "stock" => stock::run(&name),
        "adapter" => adapter::run(&name),
        "skip" => {
            // Expected failures should not launch the platform crash reporter.
            std::panic::set_hook(Box::new(|_| std::process::exit(77)));
            SKIP.store(true, Ordering::Relaxed);
            adapter::run(&name);
        }
        _ => unreachable!(),
    }
}
