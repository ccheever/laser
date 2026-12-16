"""Join the declared K modules and committed replay inputs without a Rust tree."""
import re
from pathlib import Path as P

# Import whole private declarations, keeping the shared snapshots unchanged.
# OAuth does not use grants' origin-policy parser or its second SHA engine.
imports = {
    "vendor/grants/origin.lsrk": {"gr_ipv6_text","gr_ipv4_url","gr_puny_digit","gr_label_ascii",
                                  "gr_domain","gr_host_bytes","gr_puny_payload"},
    "vendor/grants/sha256.lsrk": {"gr_HEX"},
    "vendor/grants/codec.lsrk": {"gr_number","gr_utf8_put"},
}
def module(f):
    text=P(f).read_text()
    if f in imports:
        parts=re.split(r"(?m)(?=^(?:pub )?(?:fn|const) )",text)
        defs={m[1]:part for part in parts if (m:=re.match(r"(?:pub )?(?:fn|const) (\w+)",part))}
        text="".join(defs[name] for name in sorted(imports[f]))
    return re.sub(r"(?m)^from .*\n", "", text).replace("\t","  ")+"\n"

raw = "".join(module(f) for f in P("order").read_text().split())
names=re.findall(r"(?m)^(?:pub )?(?:fn|const|sum|owner|record) (\w+)", raw)
assert len(names)==len(set(names)), "duplicate joined declaration"

def vectors():
    return (P("oracle/plan_tests.lsrk").read_text()+P("oracle/review.lsrk").read_text()+P("oracle/window_tests.lsrk").read_text()+P("oracle/buffer_tests.lsrk").read_text()+P("oracle/sweep_cases.lsrk").read_text()+P("oracle/audit.lsrk").read_text()+P("oracle/boundaries.lsrk").read_text()+P("oracle/edges.lsrk").read_text()+P("oracle/vectors.lsrk").read_text()+P("oracle/private.lsrk").read_text()+P("oracle/trace_host.lsrk").read_text()+P("oracle/traces.lsrk").read_text()).replace("\t","  ")
