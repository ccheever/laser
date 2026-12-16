// Plan supplies validated instruction ranges and &str. Vary resource
// operands, observations and UTF-8 bytes within those two input types.
fn main() {
    use exact_plan::{Opcode, Plan};
    let mut plan: Plan = contract::compile(SOURCE).unwrap().into();
    let a = plan.strings.iter().position(|v| v == "a").unwrap();
    let chart = plan.strings.iter().position(|v| v == "chart").unwrap();
    let start = plan.surfaces[0].args.iter().next().unwrap();
    let code = plan.surface_arg(start).expr;
    let at = code.offset as usize;
    assert_eq!(plan.code[at], Opcode::LoadResource as u8);
    let mut checked = 0;
    let mut seed = 0x9e3779b97f4a7c15u64;
    let mut matches = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let rune = char::from_u32((seed % 0x110000) as u32).unwrap_or('\u{fffd}');
        let word = match i % 4096 {
            0 => String::new(),
            1 => "b".into(),
            2 => "\0\n\r\u{7f}\u{10ffff}".into(),
            3 if i < 4096 => "x".repeat(65536),
            _ => format!("{rune}{seed:x}"),
        };
        let drawer = format!("{word}π");
        plan.strings.set(a, word.as_str());
        plan.strings.set(chart, drawer.as_str());
        let op = [
            Opcode::LoadResource,
            Opcode::PendingResource,
            Opcode::CurrentResource,
        ][(seed >> 32) as usize % 3];
        let operand = ((seed >> 24) % 3) as u32;
        plan.code.to_mut()[at] = op as u8;
        plan.code.to_mut()[at + 1..at + 5].copy_from_slice(&operand.to_le_bytes());
        let roster = [drawer.as_str()];
        let mut reference = original::Resources::new(&plan, &roster);
        let mut port = draw_resources::Resources::new(&plan, &roster);
        reference.issued(seed, &word);
        port.issued(seed, &word);
        let (stamp, block) = reference.status(&drawer);
        let context = || {
            format!(
                "i={i} seed={seed} name={word:?} opcode={} operand={operand}",
                op as u8
            )
        };
        assert_eq!(
            (stamp, block.map_or(0, |s| port.id(s))),
            port.status(&drawer),
            "{}",
            context()
        );
        matches += usize::from(block.is_some());
        reference.settled(seed);
        port.settled(seed);
        let expected: Vec<_> = reference.ready.iter().map(|s| port.id(s)).collect();
        assert_eq!(expected, port.drain(), "{}", context());
        checked += 1;
    }
    assert!(matches > 0 && matches < checked);
    println!("{checked} {matches}");
}
