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
    if name.endswith("vendor/engine/core_plan/display/common.lsrk"):
        return source.splitlines()[1] + "\n" + source[source.index("fn cp_display_equal("):]
    if name.endswith("vendor/engine/core_plan/display/promotions.lsrk"):
        return source[:source.index("fn cp_display_pushes(")]
    if name.endswith("vendor/engine/core_link/predicates.lsrk"):
        return source[source.index("fn cl_tagged("):source.index("@export_abi\npub fn cl_plan_uses_video(")]
    if name.endswith("vendor/engine/core_link/fonts.lsrk"):
        return source[source.index("@export_abi\npub fn cl_plan_uses_select("):]
    if name.endswith("vendor/scene/walk_stub.lsrk"):
        return (source[source.index("const SCENE_ROLES:"):source.index("// str::trim")] +
                source[source.index("fn scene_equal_word("):source.index("// 0..N are roles")])
    if name.endswith("vendor/apple/stamp/classify.lsrk"):
        return source[source.index("@export_abi\npub fn ast_heading("):source.index("@export_abi\npub fn ast_row_default(")]
    return source
