d="dev_driver.rs"
cli="bin/exact_tui_stub.rs"
# Keep match arms and guard order verbatim. Substitute a distinct token
# for each effect which would otherwise invoke a real terminal or VM.
rust = part(d,"fn profile_rank(", "/// Shared payload") + """
enum Mode{Inline,Fullscreen}
""" + part(cli,"fn parse_mode(","#[cfg(") + part(cli,"fn parse_dims(","fn main(") + """
fn key(chord:&String)->u32 {
""" + part(d,"        match chord.as_str() {","                match self.undo_stack") + """
1 }
""" + part(d,'            "Control+Alt+r" => {',"                self.sock.send") + """
2 }
""" + part(d,'            "Control+Alt+d" => {',"                self.show_details") + """
3 }
_=>0,}}
use std::time::Duration;
type Instant=Duration;
struct Kernel(bool);
impl Kernel{fn has_pending_fault(&self)->bool{self.0}}
enum DriverState {Idle, Staging{deadline:Instant},WaitingIdle(()),Probation{deadline:Instant}}
struct Driver{state:DriverState,toast:Option<((),(),Instant)>,active_raster_kernel:Option<Kernel>}
impl Driver{
""" + part(d,"    fn next_deadline(","    fn overlay(").replace("Instant::now()", "Duration::ZERO") + """
fn advance(&self,in_interaction:bool,failures:Vec<()>)->u32{
    let now=Duration::ZERO;
""" + part(d, "        match &self.state {\n            DriverState::Staging { deadline, .. } if", "                let DriverState::Staging") + """
1}
""" + part(d,"            DriverState::WaitingIdle(_) if !in_interaction", "                let DriverState::WaitingIdle") + """
2}
""" + part(d,"            DriverState::Probation { deadline, .. } => {\n                let failures", "                    let DriverState::Probation").replace("let failures = host.calls().take_structural_failures();","") + """
3
""" + part(d,"                } else if now >= *deadline {", "                    let DriverState::Probation") + """
4} else {0}}
_=>0,
}}}
"""
generated=True
faults=[("return 3\n\tif gr_eq","return 2\n\tif gr_eq"),
        ("Control+Alt+z","Control+Alt+y"),('b"inline"','b"inlinE!"'),
        ("digit>5","digit>=5"),("if failed: return 3","if failed: return 4"),
        ("end<20000000","end<19999999")]
