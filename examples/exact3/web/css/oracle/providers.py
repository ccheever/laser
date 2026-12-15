from pathlib import Path as P
import re


def stage(work):
    # The full web join resolves these by name. Select the same declarations
    # in isolation to avoid bringing in unrelated plan and URL readers.
    for name,group,symbols in [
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
        defs = [] if name=="mode" else ['from "text.lsrk" import base_validate']
        for symbol in symbols:
            defs.append(re.search(r"(?m)^(?:pub )?(?:fn|const) "+symbol+r"\b.*(?:\n\t.*)*",text)[0])
        (work/(name+".lsrk")).write_text("\n".join(defs)+"\n")
