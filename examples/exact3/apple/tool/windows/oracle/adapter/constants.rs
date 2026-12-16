include!("bridge.rs");
fn main() {
    for (edge, name) in [(true, "edge.swift"), (false, "motion.swift")] {
        let data = bytes(|dst| at_emit_effect_hooks(edge, false, !edge, dst));
        std::fs::write(name, data).unwrap();
    }
}
