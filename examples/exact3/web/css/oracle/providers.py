from pathlib import Path as P
import re


def stage(work):
    for name in ("file_map","plan_view"):
        path=P("../shared",name+".lsrk")
        (work/path.name).write_bytes(path.read_bytes())
    # The full web join resolves these by name. Select the same declarations
    # in isolation to avoid bringing in unrelated plan and URL readers.
    for name,group,symbols in [
        ("elements","nodes",["web_nodes_eq","WEB_NODES_DISPLAY","web_nodes_keep_style"]),
        ("view","resources",["web_resource_link_color"]),
        ("mode","modes",["web_modes_pin","web_modes_retained"]),
        ("escape","styles",["web_styles_put","web_styles_byte","web_styles_escaped","web_styles_escape","web_styles_html_css"]),
        ("sanitize","sanitize",["web_sanitize_append","WEB_SANITIZE_PART","web_sanitize_cut",
                                "web_escape_inline_script_part","web_escape_inline_script"])]:
        path = P(f"../{group}/{name}.lsrk")
        if group=="styles":
            copied=P("vendor/styles/escape.lsrk")
            assert P("vendor/styles/layout.lsrk").read_bytes()==P("../styles/layout.lsrk").read_bytes()
            assert copied.read_bytes()==path.read_bytes(), "refresh the shared styles escaper"
            path=copied
        text = path.read_text()
        if group=="nodes":
            text+="\n"+P("../nodes/bytes.lsrk").read_text()+"\n"+P("../nodes/registry.lsrk").read_text()
        defs = [] if name in ("mode","elements","view") else ['from "text.lsrk" import base_validate']
        for symbol in symbols:
            defs.append(re.search(r"(?m)^(?:pub )?(?:fn|const) "+symbol+r"\b.*(?:\n\t.*)*",text)[0])
        (work/(name+".lsrk")).write_text("\n".join(defs)+"\n")


def plan():
    root=P(__file__).resolve().parents[1]
    paths=[root/name for name in (root/"order").read_text().splitlines() if name.startswith("vendor/plan/")]
    for path in paths:
        assert path.read_bytes()==(root/ "../.."/path.relative_to(root/"vendor")).read_bytes(),path
    # The joined crate already has the full reader and its private text
    # dependency. Isolate just the bytecode reader for the group check.
    defs={}
    for path in paths:
        for m in re.finditer(r'(?m)^(?:pub )?(?:fn|record|const|sum) (\w+)\b[^\n]*(?:\n+\t[^\n]*)*',path.read_text()):
            defs[m[1]]=m[0]
    pending={"plan_is_literal"}
    keep=set()
    while pending:
        key=pending.pop()
        keep.add(key)
        pending |= (set(re.findall(r'\b\w+\b',defs[key])) & defs.keys()) - keep
    return "\n".join(v for k,v in defs.items() if k in keep)
