from pathlib import Path


def install(src, span):
    profile = src / "serve_js.rs"
    text = profile.read_text()
    text = lifecycle(src, text, span)
    disabled = text.index('#[cfg(not(feature = "net"))]\nmod imp {')
    start = text.index("    fn dispatch_no_net(", disabled)
    end = text.index("\n}\n\npub use imp::{", start)
    imports = text[disabled:start].replace("use ibex_value::{HeapPtr32, Value as JsValue};",
                                           "use ibex_value::Value as JsValue;")
    inert = Path("serve/oracle/adapter/inert.rs").read_text()
    profile.write_text(text[:disabled] + imports + inert + text[end:])
    net = src/"serve_js/net_rt.rs"
    source = net.read_text()
    old = "pub(super) struct SecurityPolicy {"
    end = "pub(super) enum WsOutbound {"
    policy = Path("serve/oracle/adapter/policy.rs").read_text()
    policy += "\n" + Path("serve/oracle/adapter/credit.rs").read_text()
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
    net = "use std::sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering}};\n" + net
    cases = Path("serve/oracle/cases.rs").read_text() + "\n" + Path("serve/oracle/credit_cases.rs").read_text()
    return f"mod {name} {{\nmod net_rt {{\n{net}\n}}\nmod helpers {{\n{helpers}\n}}\n" + cases + "\n}\n"


def lifecycle(src, text, span):
    controller = Path("serve/oracle/adapter/lifecycle.rs").read_text()
    outbound = Path("serve/oracle/adapter/outbound.rs").read_text()
    send = "    fn handle_op_ws_send("
    stop = "    fn stop_server("
    next_fn = "    fn build_js_request("
    dispose = "    pub fn dispose_serve_for_gen("
    end = '\n}\n\n#[cfg(not(feature = "net"))]'
    original = text[text.index(send):text.index(next_fn)]
    original = original.replace("    fn handle_op_ws_", "    pub(super) fn handle_op_ws_")
    # Use the same stock VM conversions in both arms of the channel test.
    helpers = (src / "serve_js/helpers.rs").read_text()
    helpers = helpers[:helpers.index("pub(super) fn opt_str_prop")]
    original += text[text.index(dispose):text.index(end)]
    # Only the probe includes the original implementations. It uses
    # actual watch, oneshot, unbounded and Ibex root handles.
    probe = src.parent / "examples/retirement.rs"
    imports = text[text.index("    use ibex_standalone"):text.index("    const OP_SERVE:")]
    types = text[text.index("    struct ActiveServer"):text.index("    fn bind_fn_with_id")]
    probe.write_text("""#![allow(dead_code, unused_imports)]
#[link(name="joined",kind="static")] unsafe extern "C" {}
mod tui_abi { include!(env!("TUI_ABI")); }
#[path="../src/serve_js/net_rt.rs"] mod net_rt;
use net_rt::*;
mod helpers {
""" + helpers + "}\nuse helpers::read_bytes_val;\n" + imports + types + "mod stock { use super::*;\n" +
                     original.replace("    fn stop_server(", "    pub(super) fn stop_server(") +
                     "\n}\n" + controller + outbound +
                     Path("serve/oracle/outbound.rs").read_text() +
                     Path("serve/oracle/retirement.rs").read_text())
    text = span(text, send, stop, outbound)
    text = span(text, stop, next_fn, controller)
    text = span(text, dispose, end, "")
    text = span(text, "        if staging {", "        // Accept either", "")
    text = span(text, "        if !handler.is_object() {", "        let r_opts = vm.push_root(opts);",
                """        let flags = u32::from(staging) | (u32::from(handler.is_object()) << 1);
        if let Err(message) = admit(false, flags) {
            return Err(make_err(vm, &message));
        }""")
    start = text.index("        // Validate that this request")
    text = text[:start] + span(text[start:], "            let req = ctx", "            let latest_slot =",
                """            let request = ctx.pending_reqs.get(&req_id);
            let server = request.and_then(|r| ctx.servers.get(&r.server_id));
            let flags = u32::from(request.is_some())
                | (u32::from(request.is_some_and(|r| r.ws_key.is_some())) << 1)
                | (u32::from(request.is_some_and(|r| r.pending_upgrade.is_some())) << 2)
                | (u32::from(server.is_some()) << 3);
            admit(true, flags)?;
            let req = request.unwrap();
            let server_id = req.server_id;
            let remote_addr = req.remote_addr.clone();
            let server = server.unwrap();
            let (budget, max_buf) = (server.budget.clone(), server.max_buffered_bytes);""")
    return text
