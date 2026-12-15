use crate::failure_view as original;
use exact_core_engine::{Compiled, CoreEngine};
use exact_engine_api::{Engine, FailureKind, Reply};
use exact_plan::{bytecode, bytes::Reader, Opcode};

mod k {
    include!("adapter/failure_view.rs");
}

struct Pending(bool);
impl crate::walk::Inspect for Pending {
    fn pending_more(&self, _: &str) -> bool {
        self.0
    }
}

fn guards(tag: u32, index: u64, code: &[u8], record: bool) {
    let mut reader = Reader::new(code);
    let want = match (bytecode::decode(&mut reader), bytecode::decode(&mut reader)) {
        (Ok(a), Ok(b)) => {
            reader.is_empty()
                && b.op == Opcode::Return
                && a.args[0] == index
                && matches!(
                    (tag, a.op),
                    (1, Opcode::FailedResource)
                        | (2, Opcode::FailedMoreResource)
                        | (3, Opcode::FailedMutation)
                )
        }
        _ => false,
    };
    assert_eq!(vfy::vfy_guard(tag, index, code).unwrap(), want, "{code:?}");
    if record {
        println!("{}", serde_json::json!([tag, index, code, want]));
    }
}

fn plans() {
    let source = include_str!(concat!(
        env!("RUST_TREE"),
        "/session/verify/src/requests_tests.rs"
    ));
    let extract = |name: &str| {
        source
            .split(name)
            .nth(1)
            .unwrap()
            .split("r#\"")
            .nth(1)
            .unwrap()
            .split("\"#")
            .next()
            .unwrap()
    };
    let page = extract("fn a_tail_failure_guard_names_its_witness()");
    let shared = extract("fn a_shared_failure_view_reads_the_callers_guard");
    let alias = extract("fn a_shared_failure_view_resolves_its_guard");
    let root = std::env::temp_dir().join(format!("vfy-witness-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let path = root.join("app.contract");
    for src in [page.to_owned(),page.replace("failedMore","failed").replace("tail","head"),shared.to_owned(),
        alias.replace("GUARD","if show:\n        text id testId=id"),
        alias.replace("GUARD","match some(show):\n        case some(flag):\n          if flag:\n            text id testId=id\n        case none:\n          text \"No flag\"") ]{
        std::fs::write(&path,&src).unwrap();
        let compiled=Compiled::new(&path).unwrap();
        let plan=compiled.plan();
        for name in ["item","feed","missing",""]{
            let want=original::Target::of(plan,name);
            let got=k::Target::of(plan,name);
            assert_eq!(format!("{want:?}"),format!("{got:?}"));
        }
        for (a,b) in [(original::Target::Resource(0), k::Target::Resource(0)),
                      (original::Target::Tail(0), k::Target::Tail(0)),
                      (original::Target::Mutation(0), k::Target::Mutation(0)),
                      (original::Target::Resource(1), k::Target::Resource(1))]{
            for p in [Pending(true),Pending(false)]{
                assert_eq!(format!("{:?}",a.at_release(&p,"feed")),format!("{:?}",b.at_release(&p,"feed")));
            }
            let expected=original::witness(plan,a);
            assert_eq!(expected,k::witness(plan,b));
        }
        if src.contains("resource item"){
            let mut ea=CoreEngine::compiled(&compiled,1).unwrap();
            let mut eb=CoreEngine::compiled(&compiled,1).unwrap();
            let schema=crate::key::Schema::of(plan);
            for engine in [&mut ea,&mut eb]{engine.open("/").unwrap();}
            for delivered in [false,true]{
                if delivered{
                    for e in [&mut ea,&mut eb]{
                        let work=e.take_work().pop().unwrap();
                        e.deliver(&work.capability,Reply::Failed{kind:FailureKind::Network,message:"fixture offline".into()});
                    }
                }
                let expected=original::failure_read(&mut ea,original::Target::Resource(0),schema);
                assert_eq!(expected,k::failure_read(&mut eb,k::Target::Resource(0),schema));
                assert_eq!(expected,Ok(delivered));
            }
        }
    }
    std::fs::remove_dir_all(root).unwrap();
}

pub fn run() {
    plans();
    for (tag, op) in [
        (1, Opcode::FailedResource),
        (2, Opcode::FailedMoreResource),
        (3, Opcode::FailedMutation),
    ] {
        let mut code = vec![op as u8, 1, 2, 3, 4, Opcode::Return as u8];
        let index = 0x04030201;
        for n in 0..=code.len() {
            guards(tag, index, &code[..n], true);
        }
        guards(tag, index + 1, &code, true);
        guards(tag, index + (1 << 32), &code, true);
        guards(tag % 3 + 1, index, &code, true);
        guards(
            tag,
            (tag + 1) as u64,
            &[op as u8, tag as u8 + 1, 0, 0, 0, 40],
            true,
        );
        guards(tag, 0, &[op as u8, 0, 0, 0, 0, 40], true);
        guards(
            tag,
            u32::MAX as u64,
            &[op as u8, 255, 255, 255, 255, 40],
            true,
        );
        code.push(40);
        guards(tag, index, &code, true);
        code[5] = op as u8;
        guards(tag, index, &code[..6], true);
    }
    let mut seed = 0xab9010300210u64;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut code = seed.to_le_bytes();
        let tag = 1 + (i % 3);
        if i % 5 == 0 {
            code[0] = [0, 45, 59, 51][tag as usize];
            code[5] = 40;
        }
        let index = if i % 7 == 1 {
            seed
        } else {
            (seed >> 8) & 0xffff_ffff
        };
        guards(tag, index, &code[..(seed % 9) as usize], false);
    }
    eprintln!("guards 1000000 plans 5");
}

pub fn bench() {
    use std::{hint::black_box, time::Instant};
    let src = include_str!(concat!(
        env!("RUST_TREE"),
        "/session/verify/src/requests_tests.rs"
    ));
    let page = src
        .split("fn a_tail_failure_guard_names_its_witness()")
        .nth(1)
        .unwrap()
        .split("r#\"")
        .nth(1)
        .unwrap()
        .split("\"#")
        .next()
        .unwrap();
    let plan = contract::compile(page).unwrap();
    for (name, tag, orig) in [
        ("tail", k::Target::Tail(0), original::Target::Tail(0)),
        (
            "head",
            k::Target::Resource(0),
            original::Target::Resource(0),
        ),
    ] {
        let a = k::witness(&plan, tag);
        let b = original::witness(&plan, orig);
        assert_eq!(a, b);
        eprintln!(
            "{name} target_k={} target_rust={} id_capacity_k={} id_capacity_rust={}",
            std::mem::size_of_val(&tag),
            std::mem::size_of_val(&orig),
            a.map_or(0, |s| s.capacity()),
            b.map_or(0, |s| s.capacity())
        );
        let measure = |laser: bool| {
            let start = Instant::now();
            for _ in 0..1024 {
                black_box(if laser {
                    k::witness(black_box(&plan), tag)
                } else {
                    original::witness(black_box(&plan), orig)
                });
            }
            start.elapsed().as_nanos()
        };
        black_box((measure(true), measure(false)));
        for i in 0..21 {
            let a = measure(i % 2 == 1);
            let b = measure(i % 2 == 0);
            let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
            println!("{name} {r} {k} {}", measure(false));
        }
    }
}
