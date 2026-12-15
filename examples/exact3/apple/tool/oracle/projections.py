"""Exact reachable declarations for the plan-site and control consumers."""

def declarations(path, source):
    name = path.as_posix()
    if name.endswith("vendor/kernel/schema/common.lsrk"):
        return "\n".join((source.splitlines()[0],
            source[source.index("fn sc_eq("):source.index("fn sc_lower(")],
            source[source.index("fn sc_utf8("):source.index("fn sc_skip(")],
            source[source.index("fn sc_flag("):source.index("fn sc_finite(")]))
    if name.endswith("vendor/kernel/schema/control.lsrk"):
        return source[:source.index("@export_abi\nfn test_sc_control")]
    if name.endswith("vendor/engine/core_plan/sites/clock.lsrk"):
        return source.splitlines()[0]
    if name.endswith("vendor/engine/core_plan/sites/facts.lsrk"):
        return source[source.index("fn cp_sites_node("):source.index("fn cp_sites_span(")]
    if name.endswith("vendor/engine/core_plan/sites/sites.lsrk"):
        return source[:source.index("fn cp_sites_native_paragraph(")]
    return source
