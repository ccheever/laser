use super::*;
use crate::failure_tests::{Host, Op};

// Run each history through the same engine, with a fresh session per row.
#[test]
fn publication_commands() {
    let plan = contract::compile(r#"component App
  state count = 0
  action send
    count = count + 1
  view
    column
      button "Go" press=send testId="go"
      text count.toString()
"#).unwrap();
    let mut observations = String::new();
    for history in 0..5 {
        let mut h = Host::new(&plan);
        h.apply(&Op::Open("/"));
        h.engine.window.pending_host_commands.push(state::PendingHostCommand::Blur);
        let taken = h.apply(&Op::Take);
        let first = h.last.take().unwrap_or_else(|| panic!("{taken}"));
        if history == 0 {
            assert_eq!(h.engine.refuse(first), Verdict::Accepted);
            let refused = h.engine.take_acknowledged_host_commands(first);
            observations.push_str(&format!("{history} {refused:?}\n"));
            continue;
        }
        assert_eq!(h.engine.acknowledge(first), Verdict::Accepted);
        assert!(h.apply(&Op::Press("go")).contains("Accepted"));
        let host = &mut h.engine;
        if history == 2 || history == 3 {
            host.window.pending_host_commands.push(state::PendingHostCommand::FocusWindow);
            host.window.pending_host_commands.push(state::PendingHostCommand::HideWindow);
        }
        let h = host.take_revision().unwrap().unwrap().header;
        let second = Acknowledgement::new(h.session, h.revision, h.generation);
        assert_ne!(first.revision, second.revision);
        assert_eq!(if history == 3 {host.refuse(second)} else {host.acknowledge(second)}, Verdict::Accepted);
        if history == 4 {
            host.window.pending_host_commands.push(state::PendingHostCommand::ExitFullscreen);
            host.resolve_host_commands();
        }
        let later = host.take_acknowledged_host_commands(second);
        let earlier = host.take_acknowledged_host_commands(first);
        let repeated = host.take_acknowledged_host_commands(second);
        observations.push_str(&format!("{history} {later:?} {earlier:?} {repeated:?}\n"));
    }
    std::fs::write(std::env::var_os("CE_COMMANDS").unwrap(),observations).unwrap();
}
