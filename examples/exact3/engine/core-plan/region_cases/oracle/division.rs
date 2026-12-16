use exact_core_link::{admit, boot};
use exact_core_plan::{ActionError, StyleColumn};
use exact_plan::{ActionsId, DerivesId, Plan, SlotsId};

fn main() {
    let source = include_str!("division.contract");
    let plan = Plan::decode(&contract::compile(source).unwrap().encode()).unwrap();
    assert!(admit(&plan).unwrap().missing.is_empty());
    let mut s = boot(&plan, 1, Default::default(), StyleColumn::Web).unwrap();
    let derive = DerivesId(0);
    let formula = plan.code(plan.derive(derive).body);
    let slot = |s: &exact_core_plan::Session, i| {
        s.slot(SlotsId(i)).unwrap().as_number().unwrap().to_bits()
    };
    let text =
        |s: &exact_core_plan::Session| s.reader().node_at(0).unwrap().text.try_string().unwrap();
    println!("start\t{}\t{}\t{}", slot(&s, 0), slot(&s, 1), text(&s));
    let mut seed = 0x8bc516dau32;
    let extra = (0..12).map(|_| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 31
    });
    for id in [0, 1, 0, 0, 1, 1].into_iter().chain(extra) {
        let row = &plan.actions[id as usize];
        let body = plan.code(row.body);
        let bytes: String = body
            .iter()
            .chain(formula)
            .map(|b| format!("{b:02x}"))
            .collect();
        let writes = row
            .writes
            .iter()
            .map(|i| plan.write(i).slot.0)
            .collect::<Vec<_>>();
        let [written] = writes[..] else {
            panic!("expected one declared store")
        };
        let (status, answer) = match s.action(ActionsId(id), &[]) {
            Ok(()) => (0, s.derive(derive).unwrap().as_number().unwrap().to_bits()),
            Err(ActionError::NonFiniteDerive { name }) => {
                assert_eq!(name, plan.str(plan.derive(derive).name));
                (14, u64::from(derive.0))
            }
            Err(e) => panic!("{e:?}"),
        };
        let pc = |i| s.last_write_pc(SlotsId(i)).unwrap_or(u64::MAX);
        println!(
            "{bytes}\t{id}\t{}\t0\t0\t{}\t{}\t{written}\t{status}\t{answer}\t{}\t{}\t{}\t{}\t{}",
            plan.actions.len(),
            body.len(),
            derive.0,
            slot(&s, 0),
            pc(0),
            slot(&s, 1),
            pc(1),
            text(&s)
        );
    }
}
