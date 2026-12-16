from pathlib import Path
from overlay_tools import binding, section, replace, controls


def overlay(tree):
    p=tree/"metal/src/pacing.rs"
    def read(name):
        return (Path(__file__).parent/"adapter"/f"{name}.rs").read_text()
    replace(p,"impl Shared {",binding("pacing")+binding("visitors")+binding("detach")+read("source")+read("slot")+"\nimpl Shared {")
    replace(p,"if latency.is_finite() && (1.0..=2.0).contains(&latency)", "if gm_pacing::gm_pacing_latency(latency.to_bits()).unwrap()")
    replace(p,"slot.begun += 1;\n        slot.generation", "slot.begin()")
    replace(p,"        let mut pause = false;\n        let mut stored = false;\n","")
    section(p,"        if slot.paused && drops_paused", "        let frame_thread = stored",read("deliver"))
    section(p,"        if !slot.stopping && !slot.paused && slot.delivered", "    /// The executor disables",
            """        if slot.step(2,pending.update.serial,0,awaiting_resize)==4 {
            slot.pending = Some(pending);
        }
    }""")
    replace(p,"slot.paused = true;\n        slot.generation += 1;","slot.step(3,0,0,true);")
    replace(p,"        slot.idle = 0;\n        slot.paused = false;\n        slot.last_resumed_ns = now_ns;","")
    replace(p,"if retires {\n            slot.generation += 1;\n        }","slot.step(4,0,now_ns,retires);")
    replace(p,"            slot.generation += 1;\n            slot.pending.take()", "            slot.step(5,0,0,true);\n            slot.pending.take()")
    section(p,"    pub fn detached(&self, result:", "    /// Waits at most `bound` for the pacing",read("detach"))
    section(p,"    pub fn detached(&mut self)", "    /// Waits at most `bound` for [",read("join"))
    section(p,"    pub fn orphan(&self,", "    #[cfg(debug_assertions)]",read("orphan"))
    section(p,"    pub fn pacing(&self)", "    pub fn pacer(&self) -> Option",read("status"))
    section(p,"            if let Some(reason) = &slot.fault", "            let left = deadline.",read("take"))
    replace(p,"let use_ca_link = !available && ca_available;\n        if !available && !use_ca_link {",
            "let source = choose_source(available, ca_available);\n        let use_ca_link = source == 2;\n        if source == 0 {")
    p=p.parent/"ffi/link.rs"
    section(p,"fn frame_rate(", "#[cfg(any(target_os",binding("pacing")+"""
fn frame_rate(rate: Option<f32>) -> CAFrameRateRange {
    let mut fields=[0;3];
    gm_pacing::gm_pacing_rate(rate.is_some(),rate.map_or(0,f32::to_bits),&mut fields).unwrap();
    let [minimum,maximum,preferred]=fields.map(f32::from_bits);
    CAFrameRateRange { minimum,maximum,preferred }
}
""")


def bypass(tree,cargo,run):
    # Upstream never reads back the configured rate. Observe it separately,
    # once with the live adapter and once with that adapter returning early.
    p=tree/"metal/src/ffi/link.rs"
    original=p.read_text()
    try:
        with p.open("a") as f:
            f.write("""
#[test]
fn gm_observe_scheduled_range() {
    let r=frame_rate(Some(60.0));
    assert_eq!([r.minimum,r.maximum,r.preferred],[60.0;3]);
}
""")
        name="gm_observe_scheduled_range"
        baseline=run(cargo(tree,"--lib",name),"pacing-rate-baseline.log")
        assert name+" ... ok" in baseline
        rate=controls(tree,cargo,run,"rate",[
            ("ffi/link.rs","    let mut fields=[0;3]", "    return CAFrameRateRange{minimum:0.,maximum:0.,preferred:0.};","lib",name)])
    finally:
        p.write_text(original)
    return rate+controls(tree,cargo,run,"pacing",[
        ("pacing.rs","    gm_detach::gm_pacing_source(", "    return 0;", "lib", "a_link_that_fails_to_start_leaves_the_layer_on_next_drawable"),
        ("pacing.rs","        match gm_detach::gm_pacing_status(", "        return Pacing::DisplayLink;", "lib", "without_the_link_class_the_layer_presents_through_next_drawable"),
        ("pacing.rs","            match gm_detach::gm_pacing_take(", "            return Ok(None);", "lib", "taking_an_update_resumes_a_paused_link"),
        ("pacing.rs","        let action = gm_visitors::gm_link_deliver", "        return 0;", "lib", "a_callback_begun_before_a_pause_is_retired_after_the_resume"),
        ("pacing.rs","    if gm_pacing::gm_pacing_latency", "    return Ok(latency);", "m3_m4", "m3_preferred_frame_latency_validation_and_delivery")])
