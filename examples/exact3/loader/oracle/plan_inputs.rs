// Feed the plan group's generated corpus through the loader's envelope check
// and its native plan reader. The loader suppresses every decoding error.
use exact_plan::{builder::PlanBuilder, table_id, Plan};
include!(concat!(env!("TMPDIR"), "/corpus.inc"));
mod k {
    include!(concat!(env!("TMPDIR"), "/loader.rs"));
}
mod provider {
    include!(concat!(env!("TMPDIR"), "/provider.rs"));
}

fn main() {
    let tape = corpus();
    let mut rest = tape.as_slice();
    let (mut scratch, mut payload, mut owned) = (vec![], vec![], vec![]);
    let mut w = [0; 24 + 3 * table_id::COUNT];
    let mask = table_id::ALL_MASK;
    let (mut cases, mut accepted, mut prefix) = (0, 0, 0);
    while !rest.is_empty() {
        let n = u16::from_le_bytes(rest[..2].try_into().unwrap()) as usize;
        let bytes = &rest[2..2 + n];
        rest = &rest[2 + n..];
        let reference = Plan::decode(bytes);
        let mut c = [0; 5];
        let open = k::loader_plan_begin(bytes, cases % 2 == 0, &mut c).unwrap();
        let admitted = loop {
            let tag = provider::plan_adapter_decode(
                bytes,
                mask as u64,
                (mask >> 64) as u64,
                0,
                b"",
                false,
                &mut scratch,
                &mut w,
                &mut payload,
                &mut owned,
            )
            .unwrap_or_else(|e| panic!("EXPL {cases} {bytes:?}: {e:?}"));
            match tag {
                0 => break true,
                36 if w[9] as usize > scratch.len() => scratch.resize(w[9] as usize, 0),
                36 if w[10] as usize > payload.len() || w[11] as usize > owned.len() => {
                    payload.resize(w[10] as usize, 0);
                    owned.resize(w[11] as usize, 0);
                }
                _ => break false,
            }
        };
        assert_eq!(admitted, reference.is_ok(), "EXPL {cases} {bytes:?}");
        if open != 0 {
            prefix += 1;
            let step = k::loader_plan_step(&mut c, admitted, b"", 0, 0).unwrap();
            assert_eq!(step, if admitted { 2 } else { 0 }, "step {cases} {bytes:?}");
        }
        if let Ok(plan) = reference {
            assert_eq!(open, 1, "prefix {cases} {bytes:?}");
            let label = |word: u64| {
                let p = word as u32 as usize;
                &owned[p..p + (word >> 32) as usize]
            };
            assert_eq!(
                (
                    w[11],
                    w[12],
                    label(w[17]),
                    w[24 + 3 * table_id::RESOURCES as usize],
                    w[24 + 3 * table_id::ROUTE_GUARDS as usize]
                ),
                (
                    plan.kernel_schema_digest,
                    plan.compiler_identity,
                    plan.app_id.as_bytes(),
                    plan.resources.len() as u64,
                    plan.route_guards.len() as u64
                ),
                "fields {cases} {bytes:?}"
            );
            accepted += 1;
        }
        cases += 1;
    }
    println!("{{\"cases\":{cases},\"admitted_prefixes\":{prefix},\"accepted\":{accepted}}}");
}
