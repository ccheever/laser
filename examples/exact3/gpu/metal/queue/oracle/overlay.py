from pathlib import Path
from overlay_tools import binding, section, controls


def overlay(tree):
    p=tree/"metal/src/lib.rs"
    p.write_text(p.read_text()+binding("queue")+binding("counts"))
    section(p,"macro_rules! counters {", "/// Counts from the last submit.", Path("shared/adapter/counts.rs").read_text())
    def read(name):
        return Path("queue/oracle/adapter/"+name+".rs").read_text()
    section(p,"    fn preflight(", "    fn run(",read("scan"))
    section(p,"    pub fn has_pending_work(", "    /// Command buffers committed",read("poll"))
    section(p,"    /// The absolute host time by which pending work", "    pub(crate) fn has_pending_presentation","")
    section(p,"            if self.lost {\n                return Err(fail(", "            let cmd = self","""            let mut out=[0];
            let serial=match gm_queue::gm_queue_serial(self.lost,self.flight.len() as u64,self.serial,&mut out).unwrap(){
                0=>out[0],
                1=>return Err(fail("device lost; fix: recover and rebuild".into())),
                2=>return Err(fail("completion held at in-flight limit; fix: advance completion".into())),
                3=>return Err(fail("completion serial exhausted".into())),
                _=>unreachable!()
            };""")


def bypass(tree,cargo,run):
    return controls(tree,cargo,run,"counts",[
        ("lib.rs","        gm_counts::gm_counts_add(self, 3,","        return;","surface","layer_presents_on_the_frame_command_buffer"),
        ("lib.rs","        gm_counts::gm_counts_since(","        return delta;","parity","repeated_native_binds_cost_one_pass_state_change")
    ])+controls(tree,cargo,run,"queue",[
        ("lib.rs","        let mut state = [0; 6];","        return Ok(FrameScan::default());","surface","double_present_and_detached_surface_are_refused"),
        ("lib.rs","            let serial=match gm_queue::gm_queue_serial",'            return Err(fail("skip admission".into()));',"lib","fourth_frame_refuses_without_publishing_until_completion_is_observed"),
        ("lib.rs","        let old = self.next_poll.get();","        return None;","lib","a_direct_client_keeps_no_poll_deadline")])
