"""Guard each dynamic adapter entry with its required ABI event in scratch."""
from pathlib import Path
import re

# Exclude pure type conversions and bindings of compile-time constants.
events = {
    "publish": "after_write", "unset_line": "unset_line", "read": "state",
    "flags": "state", "state": "state", "carried_kind": "cp_carried_kind",
    "column": "cp_column", "rule_of": "rule_of", "scan": "scan",
    "authored_columns": "scan", "needs_columns": "scan", "admission": "admission",
    "admit": "admission", "admit_tabbed": "admission", "in_forest": "forest_step",
    "materialize": "field", "shape": "components", "check": "lower", "lower": "lower",
    "selects_list_shape": "selects_list", "selected_regions": "selected_regions",
    "acquire": "into_plan", "into_plan": "into_plan", "needs_layout": "needs_layout",
    "admits": "route", "forest": "forest", "held": "compare",
}
symbols = sorted({e if e.startswith("cp_") else "cp_links_"+e for e in events.values()})
bits = {name: 1<<i for i,name in enumerate(symbols)}
assert len(bits)<=64

def bindings(abi):
    text=(abi/"production.rs").read_text()
    for name,bit in bits.items():
        pattern = rf"    let st = unsafe \{{ laser_{name}\(.*"
        text,n=re.subn(pattern,lambda m: m[0]+f"\n    super::mark({bit});",text)
        assert n==1,name
    return text+"\n"+Path(__file__).with_suffix(".rs").read_text()

def instrument(text):
    # Match only the small adapter fragments, with balanced Rust blocks.
    edits=[]
    for m in re.finditer(r"\bfn (\w+)\b[^{]*\{",text):
        name=m[1]
        if name not in events: continue
        event=events[name]
        bit=bits[event if event.startswith("cp_") else "cp_links_"+event]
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
