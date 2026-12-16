"""Negative controls only. Reattach original Rust receivers after the K call."""
import os
import re
import subprocess


def audit(c, env, positive):
    root = c.work/"integrated/kernel/style/src/style/calc"
    # Restore the original reader, writer and limits logic as a sibling.
    # Only the borrowed Tree representation differs in the K overlay.
    stock = (root/"wire.rs").read_text()
    (root/"stock_wire.rs").write_text(stock.replace("node_out(n, w)", "node_out(n.node(), w)", 1))
    with (root/"mod.rs").open("a") as out:
        out.write("\nmod stock_wire;\n")

    src = root/"k_wire.rs"
    wire = src.read_text()
    bridge = (root/"bridge.rs").read_text()
    calls = set(re.findall(r"laser_style::(ks_\w+)\(", wire))
    for op in ("encode", "limits"):
        part = bridge.split("fn "+op+"(", 1)[1].split("\n}", 1)[0]
        calls.update(re.findall(r"k::(ks_\w+)\(", part))
    assert calls <= set(c.stage["example_bindings"])
    # The discarded writer can return length zero under a binding fault.
    # The original assertion remains in the real integrated test.
    (root/"bridge.rs").write_text(bridge.replace("    assert_ne!(len, 0);\n    w.bytes", "    w.bytes"))
    wire = wire.replace("pub(super) fn decode(", "fn k_decode(")
    wire = wire.replace("    super::bridge::encode(entry,w)", """
    if stock(&["ks_calc_write", "ks_calc_write_text"]) {
        super::bridge::encode(entry, &mut Writer::new());
        super::stock_wire::encode(entry, w)
    } else {
        super::bridge::encode(entry, w)
    }""")
    wire = wire.replace("    super::bridge::limits(tree)", """
    let result = super::bridge::limits(tree);
    if stock(&["ks_calc_limits"]) {
        super::stock_wire::within_author_limits(tree)
    } else { result }""")
    src.write_text(wire + """
fn stock(names: &[&str]) -> bool {
    std::env::var("KS_STOCK_WIRE").is_ok_and(|s| names.contains(&s.as_str()))
}
pub(super) fn decode(r: &mut Reader<'_>, row: StyleId) -> Result<Comparison, DecodeError> {
    if stock(&["ks_calc_entry", "ks_calc_wire_tree", "ks_calc_wire_text", "ks_calc_text_accept"]) {
        drop(k_decode(&mut r.clone(), row));
        super::stock_wire::decode(r, row)
    } else { k_decode(r, row) }
}
""")
    c.cargo("integrated","build","-p","exact-kernel-style","--example","calc",env=env)
    exe = c.target/"integrated/release/examples/calc"
    trace = c.work/"wire-trace"
    outcomes = {}
    for name in sorted(calls):
        trace.write_text("")
        opts = dict(os.environ, KS_TRACE_PATH=str(trace), KS_STOCK_WIRE=name, KS_REPLACE_K=name)
        r = subprocess.run([exe], env=opts, capture_output=True, timeout=35)
        assert name in trace.read_text().splitlines(), name
        # Apply the same gate as the normal post-call challenge. The
        # original Rust answer hides that challenge, so this must fail it.
        hidden = r.returncode == 0 and r.stdout == positive.encode()
        assert hidden, (name, r.returncode, r.stderr[-600:])
        outcomes[name] = dict(stock_answer=True, sensitivity_check="refused")
    assert outcomes
    c.stage["stock_wire_controls"] = outcomes
    print("wire stock overrides refused",len(outcomes),flush=True)
