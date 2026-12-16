"""Generate the session adapter (lib.rs, stepped.rs, document.rs; make_window.py writes window.rs)
from the unmodified sources with asserted replacements. The first argument is
the unmodified src directory, the second where to write (by default the
same directory: setup.py replaces the sources in the scratch copy)."""
import subprocess
import sys
from pathlib import Path

RUST = Path(sys.argv[1])
OUT = Path(sys.argv[2]) if len(sys.argv) > 2 else RUST
text = ""


def rep(old, new, count=1):
    global text
    assert text.count(old) == count, (old, text.count(old))
    text = text.replace(old, new)


GATE_OLD = """        if self.door.writer {
            return Err(CoreVerdict::Door(DoorVerdict::Busy));
        }
        if self.scratch.document.is_some() {
            return Err(CoreVerdict::Refused(RefusalCause::Fault(
                CoreFault::InvalidPhase,
            )));
        }
        let epoch = self
            .scene
            .reader
            .epoch()
            .checked_add(1)
            .ok_or(CoreVerdict::ResourceExhausted)?;
"""
GATE_NEW = """        // K admits the turn (session/turn.lsrk).
        let mut admitted = [0u64; 1];
        let epoch = match core_k::core_turn_admit(
            self.door.writer,
            self.scratch.document.is_some(),
            self.scene.reader.epoch(),
            &mut admitted,
        )
        .unwrap()
        {
            0 => admitted[0],
            1 => return Err(CoreVerdict::Door(DoorVerdict::Busy)),
            3 => {
                return Err(CoreVerdict::Refused(RefusalCause::Fault(
                    CoreFault::InvalidPhase,
                )))
            }
            12 => return Err(CoreVerdict::ResourceExhausted),
            code => panic!("K turn admission {code}"),
        };
"""
EFFECTS_OLD = """        if self
            .effects
            .len()
            .checked_add(additional)
            .is_none_or(|n| n > self.limits.committed_effects)
        {
            return Err(CoreFault::AllocationRefused);
        }
"""
EFFECTS_NEW = """        if core_k::core_turn_effects(
            self.effects.len() as u64,
            additional as u64,
            self.limits.committed_effects as u64,
        )
        .unwrap()
            != 0
        {
            return Err(CoreFault::AllocationRefused);
        }
"""
RETIRE_OLD = """                    if self.scene.visible(id) {
                        self.arena
                            .quarantine_slot(id, epoch, &mut self.scratch.journal)?;"""
RETIRE_NEW = """                    if core_k::core_turn_retire(self.scene.visible(id)).unwrap() == 1 {
                        self.arena
                            .quarantine_slot(id, epoch, &mut self.scratch.journal)?;"""


def finish(indent):
    pad = " " * indent
    old = (pad + ".map_err(|error| match error {\n" + pad + "    CoreVerdict::Door(_) => CoreFault::StaleScope,\n"
           + pad + "    _ => CoreFault::ResourceExhausted,\n" + pad + "})?;")
    new = (pad + ".map_err(|error| {\n" + pad + "    let door = matches!(error, CoreVerdict::Door(_));\n"
           + pad + "    match core_k::core_turn_finish_fault(door).unwrap() {\n"
           + pad + "        20 => CoreFault::StaleScope,\n" + pad + "        _ => CoreFault::ResourceExhausted,\n"
           + pad + "    }\n" + pad + "})?;")
    return old, new


# lib.rs
text = (RUST / "lib.rs").read_text()
rep(GATE_OLD, GATE_NEW)
rep(EFFECTS_OLD, EFFECTS_NEW)
rep(RETIRE_OLD, RETIRE_NEW)
rep("""            self.finish(cap, None).map_err(|error| match error {
                CoreVerdict::Door(_) => CoreFault::StaleScope,
                _ => CoreFault::ResourceExhausted,
            })?;""", """            self.finish(cap, None).map_err(|error| {
                let door = matches!(error, CoreVerdict::Door(_));
                match core_k::core_turn_finish_fault(door).unwrap() {
                    20 => CoreFault::StaleScope,
                    _ => CoreFault::ResourceExhausted,
                }
            })?;""")
(OUT / "lib.rs").write_text(text)

# stepped.rs
text = (RUST / "stepped.rs").read_text()
rep(GATE_OLD, GATE_NEW)
rep(EFFECTS_OLD, EFFECTS_NEW)
rep(RETIRE_OLD, RETIRE_NEW)
rep(*finish(24))
(OUT / "stepped.rs").write_text(text)

# document.rs
text = (RUST / "document.rs").read_text()
rep("""        if s.scratch.document.is_some() && output.parent != s.scratch.document {
            return Err(CoreFault::InvalidPhase);
        }""", """        // Slots lie below SLOT_LIMIT, so the packed bits never overflow.
        let pack = |id: Option<SlotId>| id.map_or(0, |id| id.bits() + 1);
        if core_k::core_document_enter(pack(s.scratch.document), pack(output.parent)).unwrap() != 0 {
            return Err(CoreFault::InvalidPhase);
        }""")
rep("""            .guarded(|s| match s.root_read(input, RootKind::IntoView) {
                Ok(value) => Ok(Some(value)),
                Err(CoreFault::DivByZero | CoreFault::OutOfBounds | CoreFault::IntegerOverflow) => {
                    Ok(None)
                }
                Err(fault) => Err(fault),
            })""", """            .guarded(|s| match s.root_read(input, RootKind::IntoView) {
                Ok(value) => Ok(Some(value)),
                Err(fault) if core_k::core_document_optional(fault_code(fault)).unwrap() => Ok(None),
                Err(fault) => Err(fault),
            })""")
text += """
/// The status code K's documents read (types.lsrk); faults K does not
/// name map past them.
fn fault_code(fault: CoreFault) -> u32 {
    match fault {
        CoreFault::DivByZero => 1,
        CoreFault::OutOfBounds => 10,
        CoreFault::IntegerOverflow => 16,
        _ => u32::MAX,
    }
}
"""
(OUT / "document.rs").write_text(text)
for name in ["lib.rs", "stepped.rs", "document.rs"]:
    p = OUT / name
    p.write_text(subprocess.run(["rustfmt", "--edition", "2021", "--emit", "stdout"], input=p.read_text(),
                                capture_output=True, text=True, check=True).stdout)
print("ok")
