use exact_grants::{Origin, PathPrefix};
use exact_module_door::{
    lease::HostCoordinatorRegistry, Binding, CallOrigin, ModuleDoor, PermissionState, SessionGrants,
};
use exact_module_schema::*;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

include!("fixture.inc");

fn main() {
    for n in [200, 800, 1600] {
        let mut schema = door_test_schema();
        let scoped = schema
            .operations
            .iter_mut()
            .find(|op| op.name == "readScopedFile")
            .unwrap();
        scoped.name = "scope_op".into();
        let mut grants = SessionGrants::default();
        grants.allow_capability("demo.use");
        grants.allow_path_prefix("fs.read", PathPrefix::new("doc:/safe").unwrap());
        grants.allow_url_origin("net.fetch", Origin::new("http", "a.example", 80));
        let mut door = ModuleDoor::new(1, 1, Target::Ios, vec![schema], grants, true).unwrap();
        door.bind_package(
            "@exact/demo",
            "default",
            Binding::Real,
            BTreeSet::from(["core".into()]),
            true,
            PermissionState::Granted,
        )
        .unwrap();
        let mut reg = HostCoordinatorRegistry::default();
        let start = Instant::now();
        let mut initial = None;
        for i in 1..=n {
            let args = BTreeMap::from([
                ("path".to_string(), json!(format!("doc:/safe/{i}"))),
                ("url".to_string(), json!(format!("http://a.example/{i}"))),
            ]);
            door.admit_call(
                &mut reg,
                "@exact/demo",
                "scope_op",
                &args,
                i,
                CallOrigin::UserGesture,
                true,
                true,
                false,
                None,
                None,
            )
            .unwrap();
            assert_eq!(door.pending_call(i).unwrap().args, args);
            assert!(door.complete_call(&mut reg, i, false).unwrap().is_empty());
            assert_eq!(door.pending_call_count(), 0);
            let current = usage(&door);
            assert_eq!(initial.get_or_insert(current), &current, "after call {i}");
        }
        let ns = start.elapsed().as_nanos();
        let [rows, loans, text, blob] = initial.unwrap();
        println!(
            "{n} {} {ns} {rows} {loans} {text} {blob}",
            door.trace().len()
        );
    }
}
