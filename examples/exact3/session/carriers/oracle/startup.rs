// Drive carried.rs's real selector and startup body. Engine, filesystem
// preparation and resident entry report their order synchronously.
use std::path::PathBuf;
type Verifier = u32;
type AppStartup = fn(Begun, Ready, Option<Verifier>, AppCarriers, startup::AppPlan);
struct AppCarriers {
    module: Option<ModuleFactory>,
    collection: Option<fn(Begun, &Ready, &Path, u32, ModuleFactory) -> Result<(), String>>,
}
struct Begun {
    app: Option<PathBuf>,
    verifier: Option<Verifier>,
    tell: (),
}
struct Ready;
impl Ready {
    fn send(&self, result: Result<(), String>) {
        println!("ready {result:?}");
    }
}
impl Begun {
    fn prepare_dir(&mut self) -> Result<(), String> {
        println!("prepare");
        Ok(())
    }
    fn run(
        self,
        _: exact_core_engine::CoreEngine,
        next: Box<dyn FnOnce() -> bool>,
        worker: Option<Hostless>,
    ) {
        println!("run {:?} {} {}", self.verifier, next(), worker.is_some());
    }
}
fn identity(_: &Path) {}
fn calling(_: &Path) -> bool {
    true
}
fn core_engine(_: &Path) -> bool {
    false
}
fn arm_session(_: &Hostless, _: ()) {
    println!("arm");
}
mod startup {
    use super::*;
    pub enum AppPlan {
        Ordinary(Plan, ()),
        Collection(u32),
    }
    pub fn start_process_app(
        _: Begun,
        ready: Ready,
        verifier: Option<Verifier>,
        _: AppCarriers,
        _: AppPlan,
    ) {
        println!("process {verifier:?}");
        ready.send(Ok(()));
    }
}
struct Plan(u8);
impl Plan {
    fn encode(&self) -> Vec<u8> {
        vec![self.0]
    }
}
mod exact_core_plan {
    pub fn has_app_sources(plan: &super::Plan) -> bool {
        plan.0 != 0
    }
}
mod exact_core_engine {
    use super::*;
    pub struct Compiled(Plan);
    impl Compiled {
        pub fn mapped(plan: Plan, _: &(), _: PathBuf) -> Result<Self, String> {
            println!("map {}", plan.0);
            if plan.0 == 2 {
                return Err("mapping".into());
            }
            Ok(Self(plan))
        }
        pub fn plan(&self) -> &Plan {
            &self.0
        }
    }
    pub struct CoreEngine;
    impl CoreEngine {
        pub fn compiled(_: &Compiled, _: ()) -> Result<Self, String> {
            println!("engine");
            Ok(Self)
        }
    }
}
fn startup_trace() {
    use startup::AppPlan::*;
    let root = PathBuf::from(format!("app-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let launch = |plan, module: bool, linked: bool| {
        let begun = Begun {
            app: Some(root.clone()),
            verifier: None,
            tell: (),
        };
        let mut links = AppCarriers {
            module: None,
            collection: None,
        };
        if module {
            links.module = Some(Box::new(|_, bytes, _| {
                println!("open {bytes:?}");
                if bytes == [3] {
                    return Err("worker".into());
                }
                Ok(Box::new(|_| {}))
            }));
        }
        if linked {
            links.collection = Some(|begun, ready, _, id, _| {
                println!("collection {id} {:?}", begun.verifier);
                ready.send(Ok(()));
                Ok(())
            });
        }
        let start = select_startup(&root).unwrap();
        start(begun, Ready, Some(27), links, plan);
    };
    launch(Ordinary(Plan(0), ()), true, false);
    std::fs::write(root.join("app.ts"), []).unwrap();
    launch(Collection(9), false, false);
    launch(Collection(9), true, false);
    launch(Collection(9), true, true);
    for tag in 0..4 {
        launch(Ordinary(Plan(tag), ()), true, false);
    }
    std::fs::create_dir(root.join("data")).unwrap();
    std::fs::write(root.join("data/Cargo.toml"), []).unwrap();
    println!("conflict {}", select_startup(&root).err().unwrap());
    std::fs::remove_dir_all(root).unwrap();
}
