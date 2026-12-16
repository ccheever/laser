"""Connect the disposable API payload owners to the shared K descriptors."""
from pathlib import Path as P

def one(text, old, new):
    assert text.count(old)==1,old
    return text.replace(old,new)

def turns(src):
    # All engine writers use this journal sink, including timer deliveries.
    path=src/"journal.rs"
    path.write_text(one(path.read_text(),"turns: &mut Vec<Turn>,","turns: &mut OriginTurns,"))
    path=src/"state.rs"
    code=one(path.read_text(),"pub(super) turns: Vec<Turn>,","pub(super) turns: OriginTurns,")
    code=one(code,"    pub(super) forgotten: u64,\n","")
    if "ce_state_forget_log(" in code:
        # Keep the state group's diagnostic compaction and check the same
        # prefix is released. Only OriginTurns removes actual payloads.
        code=one(code,"self.turns.drain(..n as usize-h[1] as usize);",
                 "assert_eq!(self.turns.release(before), n as usize-h[1] as usize);")
        code=one(code,"self.forgotten=h[0];","assert_eq!(self.forgotten,h[0]);")
    else:
        start=code.index("        let kept = self.turns.len().saturating_sub(1)")
        code=code[:start]+"        self.turns.release(before);\n"+code[code.index("        let forgotten = self.forgotten;",start):]
    path.write_text(code+P("oracle/adapter/turns.rs").read_text())

def shell(src):
    # The combined runner installs the engine shell itself. Only the
    # standalone build needs to attach the same hooks to the stock engine.
    path=src/"lib.rs"
    code=path.read_text()
    if "shell: ce_bindings::CeEngine" in code: return
    code=one(code,"    retired: bool,","    shell: ce_bindings::CeEngine,")
    code=one(code,"            retired: false,",'''            shell: ce_bindings::ce_shell_new(
                id, 1, 1, 1, 1, u32::from(cfg!(exact_back_fence_active)),
                u32::from(cfg!(not(exact_core_no_std))), u32::from(reply_epoch.is_some()),
                1, 1, 1, 1, 1, u32::from(cfg!(not(exact_core_no_std))),
                u32::from(cfg!(all(feature = "app-modules", not(exact_core_no_std)))),
                u32::from(cfg!(not(exact_core_no_std))),
            ).unwrap(),''')
    for old,call in [
        ("self.session = Some(session);","open(&mut self.shell,1,1)"),
        ("self.closed = after(self.closed.take(), session.take_layout_retirement());",
         "exchange_closed(&mut self.shell,u32::from(self.closed.is_some()))"),
        ("self.closed = retired;","detach(&mut self.shell,u32::from(self.closed.is_some()))"),
        ("self.closed = None;","exchange_closed(&mut self.shell,0)")]:
        code=one(code,old,old+"\n        ce_bindings::ce_shell_"+call+".unwrap();")
    code=one(code,"after(self.closed.take(), open)",
             "ce_bindings::ce_shell_exchange_closed(&mut self.shell,0).unwrap();\n        after(self.closed.take(), open)")
    code=one(code,"self.retired = true;","ce_bindings::ce_shell_retire(&mut self.shell).unwrap();")
    code=one(code,"if self.retired {","if self.shell.retired != 0 {")
    path.write_text(code)
