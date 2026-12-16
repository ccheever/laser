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
    "acquire": "into_plan cp_owner_take", "into_plan": "into_plan cp_owner_take", "needs_layout": "needs_layout",
    "admits": "route", "forest": "target", "forest_request": "target",
    "kept_rows": "target", "held": "compare",
    "edge_missing": "edge", "repeated_call": "repeated",
}
holders = {
    "provide": "cp_owner_reserve", "retire": "cp_owner_recycle",
    "resolve": "cp_owner_payload", "deref": "cp_owner_payload", "as_ref": "cp_owner_payload",
    "share": "cp_owner_retain", "clone": "cp_owner_retain",
    "upgrade": "cp_owner_retain", "downgrade": "cp_owner_retain",
    "release_holder": "cp_owner_release", "drop": "cp_owner_release",
    "new": "into_plan cp_owner_take", "strong_count": "cp_owner_strong",
    "make_mut": "cp_owner_request cp_owner_answer cp_owner_payload",
}

def symbol(event):
    return event if event.startswith("cp_") else "cp_links_"+event

symbols = {symbol(e) for row in [*events.values(),*holders.values()] for e in row.split()}
symbols.update(symbol(e) for e in ("images","shape","remove","column_result"))
bits = {name: 1<<i for i,name in enumerate(sorted(symbols))}
assert len(bits)<=64

def mask(names):
    return sum(bits[symbol(e)] for e in names.split())

def bindings(abi):
    text=(abi/"production.rs").read_text()
    owner=(abi.parent/"plans/holder.rs").read_text()
    for name,bit in bits.items():
        if name.startswith("cp_owner_"):
            method=name[len("cp_owner_"):]
            start=owner.index(f"    pub fn r#{method}(")
            end=owner.index("    }",start)
            after=owner.index("?;",start)+2
            assert after<end
            owner=owner[:after]+f"\n        super::super::mark({bit});"+owner[after:]
            continue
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
    text+="\npub mod plans {\n"+owner+"\n}\n"
    return text+Path(__file__).with_suffix(".rs").read_text()

def instrument(text, table=events):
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
        if name not in table: continue
        bit=str(mask(table[name]))
        if name=="admission":
            bit+=f" | if a.missing.is_empty() {{ 0 }} else {{ {mask('remove')} }}"
        label=name
        if name=="into_plan": label+=str(len(edits))
        if name in ("drop","clone") and text.rfind(" for PlanWeak {",0,m.start())>text.rfind(" for PlanRef {",0,m.start()):
            label="weak_"+name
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

def required_entries():
    # Each actual implementation, including the two holder classes.
    return ((set(events)-{"into_plan"}) | set(holders) |
            {"weak_clone","weak_drop","binding"} | {f"into_plan{i}" for i in range(1,7)})
