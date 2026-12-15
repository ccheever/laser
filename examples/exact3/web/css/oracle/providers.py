from pathlib import Path as P
import re


def stage(work):
    # The full web join resolves these by name. Select the same declarations
    # in isolation to avoid bringing in unrelated plan and URL readers.
    for name,group,symbols in [
        ("mode","modes",["web_modes_pin","web_modes_retained"]),
        ("escape","styles",["web_styles_put","web_styles_byte","web_styles_escaped","web_styles_escape","web_styles_html_css"]),
        ("sanitize","sanitize",["web_sanitize_append","web_escape_inline_script"])]:
        text = P(f"../{group}/{name}.lsrk").read_text()
        defs = [] if name=="mode" else ['from "text.lsrk" import base_validate']
        for symbol in symbols:
            defs.append(re.search(r"(?m)^(?:pub )?fn "+symbol+r"\b.*(?:\n\t.*)*",text)[0])
        (work/(name+".lsrk")).write_text("\n".join(defs)+"\n")
