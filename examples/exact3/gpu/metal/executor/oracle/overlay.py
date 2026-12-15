from pathlib import Path
from overlay_tools import section, binding, replace, controls


def overlay(tree):
    p=tree/"metal/src/frame_executor.rs"
    section(p,"    fn forecast_period_ns(", "/// Retires callbacks", """
    fn forecast_period_ns(&self)->u64 {
        gm_executor::gm_executor_period(self.min_period_ns,0,false,false,&mut [0]).unwrap()
    }
    fn update_period_ns(&mut self,target_ns:u64)->u64{
        let mut previous=[self.last_target_ns.unwrap_or_default()];
        let n=gm_executor::gm_executor_period(self.min_period_ns,target_ns,true,self.last_target_ns.is_some(),&mut previous).unwrap();
        self.last_target_ns=Some(previous[0]);
        n
    }
}
"""+binding("executor"))
    section(p,"fn secs_to_ns(", "impl FrameExecutor<MetalDevice>", """
fn secs_to_ns(seconds:f64)->Option<u64>{
    let mut n=[0];
    gm_executor::gm_executor_seconds(seconds.to_bits(),&mut n).unwrap().then_some(n[0])
}
""")
    section(p,"        if !self.updates_enabled {\n            loop {", "    fn updates(",
            Path("executor/oracle/adapter/wait.rs").read_text())
    section(p,"        if d.has_pending_presentation(id) {","    fn visible(", """
        let pending=d.has_pending_presentation(id);
        let now=if pending{ffi::host_time_ns()}else{0};
        gm_executor::gm_executor_expiry(pending,now,began).unwrap()
    }
""")
    replace(p,"1_000_000_000u64.div_ceil(u64::from(hz.get()))","gm_executor::gm_executor_rate(hz.get()).unwrap()")


def bypass(tree,cargo,run):
    p=tree/"metal/src/frame_executor.rs"
    saved=p.read_text()
    try:
        p.write_text(saved+"""
#[test]
fn gm_observe_expiry_and_duration(){
    assert_eq!(secs_to_ns(0.25),Some(250000000));
    let e=MetalFrameExecutor::new(SurfaceId(5));
    let d=MetalDevice::new(Capabilities::default()).unwrap();
    assert_eq!(e.expires(&d,SubmissionId(0),99),99);
}
""")
        name="gm_observe_expiry_and_duration"
        assert name+" ... ok" in run(cargo(tree,"--lib",name),"executor-baseline.log")
        timing=controls(tree,cargo,run,"timing",[
            ("frame_executor.rs","    let mut n=[0];","    return None;","lib",name),
            ("frame_executor.rs","        let pending=d.has_pending_presentation(id);","        return 0;","lib",name)])
    finally:
        p.write_text(saved)
    return timing+controls(tree,cargo,run,"executor",[
        ("frame_executor.rs",anchor,early,"lib",name) for anchor,early,name in [
            ("        let mut previous=[self.last_target_ns", "        return 0;", "disabling_updates_forgets_the_last_target"),
            ("        let period=self.forecast_period_ns();", "        return Ok(Wait::Rest);", "poll_deadlines_do_not_put_off_the_forecast_update"),
            ("        self.min_period_ns = gm_executor", "        return Ok(());", "recovery_forgets_the_lost_generations_rate_cap")]])
