from pathlib import Path
from overlay_tools import binding, section, replace, controls


def overlay(tree):
    p=tree/"metal/src/pacing.rs"
    def read(name):
        return Path(f"pacing/oracle/adapter/{name}.rs").read_text()
    replace(p,"impl Shared {",binding("pacing")+binding("pacing_owner")+binding("pacing_device")+binding("pacing_store")+read("quarantine")+read("cell")+read("slot")+"\nimpl Shared {")
    replace(p,"pub pending: Option<Pending>,","pub pending: PendingLoan,")
    replace(p,"    pub idle: u32,", "    state: owner::GmPacingSlot,")
    replace(p,"    pub delivered: u64,", "")
    section(p,"    /// Monotonic host timestamp (ns) of the latest", "    /// Frame thread parked", "")
    section(p,"    /// Callbacks begun,", "    stopping: bool,", "")
    replace(p,"let mut released = Vec::with_capacity(2);","let released;")
    replace(p,"if latency.is_finite() && (1.0..=2.0).contains(&latency)", "if gm_pacing::gm_pacing_latency(latency.to_bits()).unwrap()")
    replace(p,"slot.begun += 1;\n        slot.generation", "slot.step(0,0,0,false)")
    replace(p,"        let mut pause = false;\n        let mut stored = false;\n","")
    section(p,"        if slot.paused && drops_paused", "        let frame_thread = stored",read("deliver"))
    section(p,"        if !slot.stopping && !slot.paused && slot.delivered", "    /// The executor disables",
            """        if slot.step(2,pending.update.serial,0,awaiting_resize)==4 {
            let displaced = slot.pending.replace(pending);
            drop(slot);
            drop(displaced);
        }
    }""")
    replace(p,"slot.paused = true;\n        slot.generation += 1;","slot.step(3,0,0,true);")
    replace(p,"        slot.idle = 0;\n        slot.paused = false;\n        slot.last_resumed_ns = now_ns;","")
    replace(p,"if retires {\n            slot.generation += 1;\n        }","slot.step(4,0,now_ns,retires);")
    replace(p,"            slot.generation += 1;\n            slot.pending.take()", "            slot.step(5,0,0,true);\n            slot.pending.take()")
    section(p,"        let Some(drawable) = &self.drawable", "pub(super) use ffi::Claim",read("extent"))
    replace(p,"slot.fault.get_or_insert(reason);","if slot.step(6,0,0,false)!=0 {slot.fault=Some(reason);}")
    section(p,"        if result.is_ok()", "        slot.detached = Some(result);",
            """        if slot.step(7,0,0,result.is_ok())!=0 {
            release(slot.orphan.take().unwrap());
        }""")
    replace(p,"left.min(Duration::from_millis(5))","wait_slice(left)",2)
    section(p,"            slot.last_resumed_ns = ffi::host_time_ns();\n            slot.paused = link.paused;",
            "        let link = ffi::LinkThread::start", "            slot.step(10,0,ffi::host_time_ns(),link.paused);\n        }")
    section(p,"        slot.idle = 0;\n        if std::mem::take", "    /// Retires the pending drawable",read("next"))
    replace(p,"slot.stopping = true;", "slot.step(9,0,0,false);")
    section(p,"            let report = self.shared.slot().detached.clone();", "        self.outcome.clone()", """
            let report = { self.shared.slot().row().detached };
            let action = owner::gm_link_retire(report, self.link.finished()).unwrap();
            self.outcome = match action {
                0 => None,
                1 => Some(self.link.join().and(self.shared.slot().detached.clone().unwrap())),
                2 => Some(self.link.join().and(Err(
                    "the Metal pacing thread ended without detaching its link".into(),
                ))),
                _ => unreachable!(),
            };
        }""")
    section(p,"        match &slot.detached {","    #[cfg(debug_assertions)]", """
        match slot.step(8,0,0,false) {
            0 => { slot.orphan=Some(claim); None }
            1 => Some((claim,true)),
            2 => Some((claim,false)),
            _ => unreachable!(),
        }
    }""")
    section(p,"    pub fn pacing(&self)", "    pub fn pacer(&self)",read("state"))
    replace(p,"match &s.pacing {\n            Paced::Stopping(..) =>", """match owner::gm_pacing_start(s.pacing.kind(),false,false).unwrap() {
            3 =>""")
    replace(p,"Paced::Undetached(reason) => {","4 => {\n                let Paced::Undetached(reason)=&s.pacing else { unreachable!() };")
    replace(p,"let use_ca_link = !available && ca_available;\n        if !available && !use_ca_link {",
            """let choice=owner::gm_pacing_start(s.pacing.kind(),available,ca_available).unwrap();
        let use_ca_link=choice==1;
        if choice==2 {""")
    replace(p,"VecDeque::with_capacity(INSTRUMENT_FRAMES)","VecDeque::with_capacity(owner::gm_pacing_capacity().unwrap() as usize)")
    replace(p,"usize::from(shared.is_some()) + usize::from(pending) + usize::from(link_alive)",
            "owner::gm_pacing_alive(shared.is_some(), pending, link_alive).unwrap() as usize")
    replace(p,'reason.contains("replace the layer")',
            "quarantine(reason.as_bytes(),u32::MAX as usize)")
    section(p,"    pub(super) fn pacer(&self, surface:", "    /// Waits on the GPU thread",read("access"))
    section(p,"        if !s.visible() {","    /// Updates the paced link",read("handoff"))
    section(p,"    pub fn pacing_probe(&self, surface:", "/// Weak references", """
    pub fn pacing_probe(&self, surface: SurfaceId) -> Result<PacingProbe, String> {
        self.lookup_pacer(surface,true).map(Pacer::probe)
    }
}
""")
    p=p.parent/"ffi/link.rs"
    replace(p, "mpsc::Sender<Job>", "mpsc::Sender<Envelope>")
    replace(p, "mpsc::Receiver<Job>", "mpsc::Receiver<Envelope>")
    replace(p, "            .send(job)", "            .send(wire(job))")
    replace(p, "enum Job {",read("mail")+"\nenum Job {")
    replace(p, "    config: LinkConfig,\n) -> Result<ActiveLink", "    config: Scheduled,\n) -> Result<ActiveLink")
    replace(p, "    config: LinkConfig,\n    jobs:", "    config: Scheduled,\n    jobs:")
    replace(p, "        let (started, receive)", "        let config = plan(config);\n        let (started, receive)")
    section(p,"    let LinkConfig {", "    #[cfg(any(target_os", """
    let rate = (config.has_rate != 0).then(|| f32::from_bits(config.rate_bits));
    let latency = (config.has_latency != 0).then(|| f32::from_bits(config.latency_bits));
    let use_ca_link = config.ca_link != 0;
    let paused = config.paused != 0;""")
    section(p, "    'run: loop {", "    drop(link);", read("jobs"))
    replace(p, "impl LinkControl {", binding("pacing_jobs")+"""impl LinkControl {
    fn command(&self, kind: u32, job: Job) -> Result<Duration, String> {
        let sent = self.send(job);
        match gm_pacing_jobs::gm_pacing_control(kind, sent.is_ok()).unwrap() {
            1 => Err(sent.unwrap_err()),
            ns => Ok(Duration::from_nanos(ns)),
        }
    }
""")
    replace(p,"self.send(Job::Pause).or(Ok(()))","self.command(0, Job::Pause).map(drop)")
    replace(p,"self.send(Job::Resume)","self.command(1, Job::Resume).map(drop)")
    replace(p,"self.send(Job::Rate(rate, reply))?", "let wait=self.command(2, Job::Rate(rate, reply))?")
    replace(p,"self.send(Job::Latency(latency, reply))?", "let wait=self.command(3, Job::Latency(latency, reply))?")
    replace(p,"recv_timeout(Duration::from_secs(1))","recv_timeout(wait)",2)
    replace(p,"self.send(Job::Stop)","self.command(4, Job::Stop)")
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
        ("pacing.rs","        let choice=owner::gm_pacing_start", "        return Ok(Pacing::NextDrawable(LINK_ABSENT));",
         "lib", "a_link_that_fails_to_start_leaves_the_layer_on_next_drawable"),
        ("pacing.rs","        match owner::gm_pacing_state", "        return Pacing::DisplayLink;",
         "lib", "without_the_link_class_the_layer_presents_through_next_drawable"),
        ("pacing.rs","            let action = owner::gm_link_take", "            return Ok(None);",
         "lib", "taking_an_update_resumes_a_paused_link"),
        ("pacing.rs","        let action = owner::gm_link_slot", "        return 0;", "lib", "a_callback_begun_before_a_pause_is_retired_after_the_resume"),
        ("pacing.rs","    if gm_pacing::gm_pacing_latency", "    return Ok(latency);", "m3_m4", "m3_preferred_frame_latency_validation_and_delivery")])
