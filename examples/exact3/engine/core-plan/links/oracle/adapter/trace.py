"""Guard each dynamic adapter entry with its required ABI events in scratch."""
from pathlib import Path
import re

# Exclude pure type conversions and bindings of compile-time constants.
events = {
    "publish": "begin_write after_write", "unset_line": "unset_line", "read": "state",
    "flags": "state", "state": "state", "carried_kind": "cp_carried_kind",
    "column": "cp_column", "rule_of": "rule_of", "scan": "scan",
    "authored_columns": "scan", "needs_columns": "scan", "admission": "column_link admission",
    "admit": "admission", "admit_tabbed": "admission", "in_forest": "forest_step",
    "materialize": "field", "shape": "components", "check": "lower", "lower": "lower",
    "selects_list_shape": "selects_list", "selected_regions": "selected_regions",
    "acquire": "into_plan", "into_plan": "into_plan", "needs_layout": "needs_layout",
    "admits": "route", "forest": "forest", "forest_request": "forest",
    "kept_rows": "forest", "held": "compare",
}
def symbol(event):
    return event if event.startswith("cp_") else "cp_links_"+event

symbols = {symbol(e) for row in events.values() for e in row.split()}
symbols.update(symbol(e) for e in ("images","shape","remove","column_result"))
bits = {name: 1<<i for i,name in enumerate(sorted(symbols))}
assert len(bits)<=64

def mask(names):
    return sum(bits[symbol(e)] for e in names.split())

def bindings(abi):
    text=(abi/"production.rs").read_text()
    for name,bit in bits.items():
        pattern = rf"    let st = unsafe \{{ laser_{name}\(.*"
        after=f"\n    super::mark({bit});"
        # These calls depend on the actual K result. An unrelated call
        # elsewhere in the template cannot satisfy the obligation.
        if name=="cp_column":
            after+=f"\n    if out_ret {{ super::require({mask('column_result')}); }}"
        if name=="cp_links_shape":
            after+=f"\n    if matches!(out_ret,3|5|6|7) {{ super::require({mask('field')}); }}"
        text,n=re.subn(pattern,lambda m: m[0]+after,text)
        assert n==1,name
    text+=f"\nconst BINDING:u64={mask('images shape')};\n"
    return text+Path(__file__).with_suffix(".rs").read_text()

def instrument(text):
    if "Template::declared(" in text:
        # Wrap the callback from outside so substituting its entire body
        # with the Rust reference still executes the check on each row.
        assert text.count("|b| {")==1
        text=text.replace("|b| {","crate::cp_port::binding(|b| {")
        end=text.index("\n        },\n    )",text.index("crate::cp_port::binding("))
        text=text[:end]+text[end:].replace("},","}),",1)
    # Match only the small adapter fragments, with balanced Rust blocks.
    edits=[]
    for m in re.finditer(r"\bfn (\w+)\b[^{]*\{",text):
        name=m[1]
        if name not in events: continue
        bit=str(mask(events[name]))
        if name=="admission":
            bit+=f" | if a.missing.is_empty() {{ 0 }} else {{ {mask('remove')} }}"
        label=name
        if name=="into_plan": label+=str(len(edits))
        start=m.end()
        depth=1
        for end in range(start,len(text)):
            if text[end]=="{": depth+=1
            if text[end]=="}": depth-=1
            if not depth: break
        assert depth==0,name
        edits.append((start,end,label,bit))
    for start,end,name,bit in reversed(edits):
        header=f"""
        static ONCE: std::sync::Once = std::sync::Once::new();
        crate::cp_port::checked("{name}", {bit}, &ONCE, || {{
"""
        text=text[:start]+header+text[start:end]+"})\n"+text[end:]
    return text
