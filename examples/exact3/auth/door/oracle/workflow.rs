// The test support owns temporary files and a loopback provider. Keep
// only state and public outcomes. Never serialize a random identity.
use crate::support::{other, Host, World};
use exact_auth_door::Phase;
fn observe(step: &str, h: &Host<'_>) {
    let phase = match h.door.phase() {
        Phase::Outside => 0,
        Phase::Starting => 1,
        Phase::Inside => 2,
        Phase::Closing => 3,
        Phase::Failed => 4,
    };
    println!(
        "view\t{step}\t{phase}\t{}\t{}\t{}\t{}\t{}\t{}",
        h.door.partition().is_some(),
        h.door.settled(),
        h.door.read_landed(),
        h.door.generation(),
        h.steps,
        h.held.len()
    );
}
pub fn cases() {
    native_product();
    let world = World::new();
    denied();
    parking();
    opener(&world);
    leases(&world);
    let mut h = world.launch();
    h.settle();
    observe("cold", &h);
    h.failing = 1;
    h.press("sign-in");
    observe("retry", &h);
    h.hold = true;
    h.press("sign-in");
    observe("inside", &h);
    let work = h.held.pop().unwrap();
    let c = work.capability();
    other(&world).sign_out().unwrap();
    h.settle_local();
    observe("retired", &h);
    let issued = c.generation();
    let current = h.door.generation();
    let held = h.door.dispatch(&work, |_| ()).is_ok();
    println!("dispatch\t{issued}\t{current}\t{held}");
}

fn opener(world: &World) {
    use exact_engine_origin::CollectionLinks;
    use exact_origin_start::Launched;
    use exact_plan::collection::{Admission, CollectionPlan};
    use std::{cell::Cell, rc::Rc};
    let mut product = crate::support::product(world.draws.clone());
    let calls = Rc::new(Cell::new(0));
    let (observed, make) = (calls.clone(), product.platform.clone());
    product.platform = Rc::new(move || {
        observed.set(observed.get() + 1);
        make()
    });
    let session = product.session;
    let open = product.opener();
    for epoch in [0, 37] {
        let before = calls.get();
        let plan = CollectionPlan::decode_with_account(
            &world.envelope,
            Admission::Open,
            CollectionPlan::decode_extended,
        )
        .unwrap();
        let selection = CollectionLinks::for_admitted_plan(&plan)
            .select(plan)
            .unwrap();
        let app_id = selection.plan().plan().app_id.clone();
        let result = open(selection, Launched { app_id, epoch });
        println!(
            "product\t{session}\t{epoch}\t{}\t{}",
            calls.get() - before,
            result.is_ok()
        );
    }
}

fn leases(world: &World) {
    for (wait, revision, mode) in [
        (true, 0, 0),
        (false, 0, 0),
        (true, 1, 0),
        (true, 0, 1),
        (false, 0, 2),
        (true, 0, 2),
    ] {
        if mode == 1 {
            world.store.backend().refuse_leases(1);
        }
        if mode == 2 {
            world.store.backend().fail_lease(0);
        }
        let mut count = 0;
        let held = world
            .store
            .committed()
            .holding(revision, wait, &mut || count += 1);
        use exact_auth_door::Unheld;
        let result = match held {
            Ok(()) => 0,
            Err(Unheld::Busy) => 1,
            Err(Unheld::Unreadable) => 2,
            Err(Unheld::Moved) => 3,
        };
        println!("lease\t{wait}\t{revision}\t{mode}\t{count}\t{result}");
    }
}

fn parking() {
    use exact_engine_api::{Reply, Verdict};
    let world = World::new();
    let mut host = world.launch();
    host.settle();
    host.hold = true;
    host.press("sign-in");
    let work = host.held.pop().unwrap();
    host.door.dispatch(&work, |_| ()).unwrap();
    let c = work.capability();
    let reply = || Reply::Response {
        status: 401,
        headers: vec![],
        body: vec![],
    };
    let first = host.door.deliver(c, reply());
    let steps = host.door.take_refresh();
    let duplicate = host.door.deliver(c, reply());
    host.door.cancel(c);
    let stale = host.door.deliver(c, reply());
    println!(
        "parking\t{}\t{}\t{}\t{}\t{}",
        first == Verdict::Queued,
        steps.len(),
        duplicate == Verdict::StaleGeneration,
        stale == Verdict::StaleGeneration,
        host.door.take_refresh().len()
    );
}

fn denied() {
    use exact_auth_oauth::AuthError;
    use exact_engine_api::Verdict;
    let world = World::new();
    let mut h = world.launch();
    h.settle();
    h.post("sign-in", None);
    h.door.pump();
    let mut steps = h.door.take_sign_in();
    let count = steps.len();
    let step = steps.pop().unwrap();
    let open = h.door.attempt() == Some(step.ticket());
    let first = h
        .door
        .authorized(step.ticket(), Err(AuthError::AccessDenied));
    let active = h.door.attempt().is_some();
    let second = h
        .door
        .authorized(step.ticket(), Err(AuthError::AccessDenied));
    println!(
        "denied\t{count}\t{open}\t{}\t{active}\t{}\t{}",
        first == Verdict::Accepted,
        second == Verdict::StaleGeneration,
        h.door.take_sign_in().len()
    );
}

// Exercise the native-directory entry point separately from World::launch,
// whose fixtures supply their own directory factory.
fn native_product() {
    use exact_auth_door::{AccountDoor, DoorConfig};
    use exact_plan::collection::CollectionPlan;
    use std::{sync::Arc, time::Duration};
    let world = World::new();
    for valid in [true, false] {
        let config = DoorConfig {
            auth: world.auth(),
            envelope: if valid {
                world.envelope.clone()
            } else {
                Vec::new()
            },
            read: CollectionPlan::decode_extended,
            base: world.base(),
            grants: vec![crate::support::SECRET.to_owned()],
            url: "/".into(),
            silent: Duration::from_secs(60),
        };
        let result = AccountDoor::launch(
            config,
            crate::support::product(world.draws.clone()),
            &world.store,
            Arc::new(|| {}),
        );
        if let Ok(door) = &result {
            assert!(matches!(door.phase(), Phase::Outside));
        }
        println!("native_product\t{valid}\t{}", result.is_ok());
    }
}
