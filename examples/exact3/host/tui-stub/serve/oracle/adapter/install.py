from pathlib import Path


def install(src, span):
    net = src/"serve_js/net_rt.rs"
    source = net.read_text()
    old = "pub(super) struct SecurityPolicy {"
    end = "pub(super) struct BudgetGuard {"
    policy = Path("serve/oracle/adapter/policy.rs").read_text()
    net.write_text(span(source, old, end, policy).replace("use std::collections::HashSet;",""))
    helpers = src/"serve_js/helpers.rs"
    original = helpers.read_text()
    imports = original[:original.index("pub(super) fn make_err")]
    replacement = imports.replace("use std::collections::HashSet;","") + Path("serve/oracle/adapter/helpers.rs").read_text()
    helpers.write_text(replacement)
    # Exercise both modules with genuine Ibex objects and no socket.
    probe = src.parent/"examples/helper_probe.rs"
    probe.write_text("""#![allow(dead_code, unused_imports)]
#[link(name="joined",kind="static")] unsafe extern "C" {}
mod tui_abi { include!(env!("TUI_ABI")); }
""" + model("stock", "use std::collections::HashSet;\n"+source[source.index(old):source.index(end)], original) +
        model("adapted", policy, replacement) + Path("serve/oracle/live.rs").read_text())


def model(name, net, helpers):
    return f"mod {name} {{\nmod net_rt {{\n{net}\n}}\nmod helpers {{\n{helpers}\n}}\n" + Path("serve/oracle/cases.rs").read_text() + "\n}\n"
