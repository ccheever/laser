"""Scratch-only faults for the native Rust comparison and integration."""
import re

# These queries have a direct counterpart in the stock store. lookup_why
# publishes its result through view, independently of its I/O operation.
queries = {
    "has_ram_ticket": ("has_ram_ticket", "out_ret = !out_ret;"),
    "get_ram": ("get_ram", "out_ret = 0;"),
    "is_evicted_holder": ("check", "out_ret = !out_ret;"),
    "has_reference": ("has_reference", "out_ret = !out_ret;"),
    "lookup_why": ("view", "dst[7] = 3;"),
}


def query_bindings(code):
    for query, (binding, change) in queries.items():
        call = "    let st = unsafe { laser_ses_archive_" + binding + "("
        assert code.count(call) == 1
        pos = code.index(call)
        end = code.index("    Ok(out_ret)", pos)
        enabled = f'std::env::args().nth(3).as_deref()==Some("{query}")'
        code = code[:pos] + f"""
    if {enabled} && std::env::args().nth(4).as_deref()==Some("skip") {{
        eprintln!("skipped {query}");
        return Err(LaserError::ContractViolation);
    }}
""" + code[pos:end] + f"""
    if {enabled} {{
        static HIT: std::sync::Once = std::sync::Once::new();
        HIT.call_once(|| eprintln!("changed {query}"));
        {change}
    }}
""" + code[end:]
    return code


def check_queries(run, exe):
    results = {}
    for route in ("ordinary", "paged"):
        text = run(exe, "queries", route)
        counts = {k: int(v) for k, v in re.findall(r"(\w+)=(\d+)", text)}
        assert counts["queries"] and min(counts.values()) > 0
        controls = {}
        for query in queries:
            # Check three separate processes. The last must detect that
            # returning the stock answer masks the changed K result.
            exits = {}
            for mode in ("skip", "change", "rust"):
                rc, log = run(exe, "queries", route, query, mode, fail=None)
                if mode == "skip":
                    assert rc and f"skipped {query}" in log, log[-500:]
                else:
                    assert f"changed {query}" in log, log[-500:]
                    if mode == "change":
                        assert rc and f"detected {query} mismatch" in log, log[-500:]
                    else:
                        assert rc and f"K answer ignored for {query}" in log, log[-500:]
                exits[mode] = rc
            controls[query] = exits
        results[route] = dict(counts=counts, controls=controls)
    return results


def replacement(name):
    """Supply a wrong Ok value of the binding's actual result type."""
    operation = name[len("ses_archive_"):]
    if operation in ("check", "has_ram_ticket", "has_reference"):
        return "!out_ret"
    if operation in ("lookup", "spill", "ack"):
        return "99"
    if operation in ("decode", "encode", "segment", "window"):
        return "-2"
    return {
        "disk_bytes": "u64::MAX",
        "ram_len": "u32::MAX",
        "route": "1",
    }.get(operation, "Default::default()")
