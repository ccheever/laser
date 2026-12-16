// Both implementations run in one optimized process. The example root
// contains the adapter. The external crate is the stock Cargo library.
use super::*;
use exact_module_door::Binding;
use exact_module_doubles::*;
const N: u32 = 1_000_000;

fn word(seed: &mut u64) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 16) as u32
}
fn pick<'a>(seed: &mut u64, set: &[&'a str]) -> &'a str {
    set[word(seed) as usize % set.len()]
}
fn atom(seed: &mut u64, i: u32) -> String {
    let mut s = pick(
        seed,
        &[
            "",
            " ",
            "\t",
            "\n",
            "\r",
            "\0",
            "\u{85}",
            "\u{3000}",
            "\u{301}",
            "\u{200d}",
            "\u{10ffff}",
            "𐐷",
            "é",
            "a",
            "'",
            "\"",
            "\\",
            "a\r\nb",
            "🦀",
        ],
    )
    .to_owned();
    if i % 128 == 0 {
        s = "x".repeat([511, 512, 513, 4096][(i / 128 % 4) as usize]);
    } else if i % 4 == 1 {
        s.push(char::from_u32(word(seed) % 0x110000).unwrap_or('x'));
    } else if i % 4 == 2 {
        s.push((i >> 2) as u8 as char);
    }
    s
}
fn env() -> StepEnv {
    StepEnv {
        now_ms: 0,
        target: Target::Ios,
        provider: "default".into(),
        grants: Default::default(),
        binding: Binding::Double,
    }
}
fn unicode() {
    let mut n = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let mut buf = [0; 4];
        let bytes = c.encode_utf8(&mut buf).as_bytes();
        assert_eq!(
            k::la_native(&mut [0], 1, true, false, bytes, 0).unwrap() == 13,
            c.is_whitespace(),
            "U+{:X}",
            c as u32
        );
        n += 1;
    }
    println!("unicode {n}");
}
use exact_module_door::{
    lease::HostCoordinatorRegistry, ModuleDoor, PermissionState, SessionGrants,
};
use exact_pkg_local_auth as rust;
fn door() -> ModuleDoor {
    let mut grants = SessionGrants::default();
    grants.capabilities.insert("local-auth".into());
    let mut d = ModuleDoor::new(2, 1, Target::Ios, vec![rust::schema()], grants, false).unwrap();
    d.bind_package(
        PACKAGE_ID,
        "default",
        Binding::Real,
        ["core".into()].into(),
        true,
        PermissionState::Granted,
    )
    .unwrap();
    d
}
pub fn run() {
    unicode();
    let mut seed = 37;
    let env = env();
    let mut initial = rust::LocalAuthReducer.initial_state();
    let mut n = 0;
    // Bound trace retention by resetting the two real doors in lockstep.
    for block in 0..N / 100 {
        let (mut left, mut right) = (door(), door());
        let (mut a, mut b) = (
            HostCoordinatorRegistry::default(),
            HostCoordinatorRegistry::default(),
        );
        let mut r =
            rust::native::LocalAuthNativeHost::new(rust::native::UnboundLocalAuthEdge::default());
        let mut h = native::LocalAuthNativeHost::new(native::UnboundLocalAuthEdge::default());
        for j in 0..100 {
            let i = block * 100 + j;
            let reason = atom(&mut seed, i);
            let bio = if j % 8 == 0 { "strong-class3" } else { &reason };
            initial.durable["biometry"] = json!(bio);
            initial.session["authenticatedCount"] = json!(match i % 4 {
                0 => u64::MAX,
                1 => u64::MAX - 1,
                _ => u64::from(i),
            });
            let name = pick(
                &mut seed,
                &["authenticate", "canAuthenticate", "canAuthenticate", ""],
            );
            let input = ReducerInput::Call {
                request_id: i.into(),
                operation: if name.is_empty() {
                    reason.clone()
                } else {
                    name.into()
                },
                args: Default::default(),
            };
            assert_eq!(
                LocalAuthReducer.step(&initial, &input, &env),
                rust::LocalAuthReducer.step(&initial, &input, &env),
                "{i} {input:?} {reason:?}"
            );
            assert_eq!(
                k::la_protects(bio.as_bytes()).unwrap(),
                bio == "strong-class3",
                "{i} {bio:?}"
            );
            assert_eq!(
                caps_json(bio, i % 2 == 0),
                json!({"biometry":bio,"canProtectSecrets":i%2==0}),
                "{i} {bio:?}"
            );
            let expected = r.authenticate(&mut left, &mut a, 1, true, true, &reason);
            let got = h.authenticate(&mut right, &mut b, 1, true, true, &reason);
            assert_eq!(got, expected, "{i} {reason:?}");
            n += 1;
        }
    }
    println!("reason {n}\nbiometry {n}\nreply {n}\nreducer {n}");
}
