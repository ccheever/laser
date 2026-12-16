"""The Format 7 field vocabulary in the same order as the plan decoder."""
import json
import re
from pathlib import Path

def declarations(tree):
    schema=json.loads((tree/"plan/tables/format.json").read_text())
    fields={t["name"]:[f["name"] for f in t["fields"]] for t in schema["tables"]}
    assert len(fields)==60
    fields["header"]=[f["name"] for f in schema["header"]]+["ext_features","compiler_identity","pool_mask"]
    fields["directory"]=["table_id"]
    fields["resource_pages"]+=["args","gate"]
    fields["list_maxima"]+=["count"]
    fields["strings"]=[]
    fields["Stdlib"]=[]
    offsets=bytearray()
    names=""
    for table,items in fields.items():
        offsets.extend(len(names).to_bytes(2,"little"))
        assert all(re.fullmatch(r"[a-zA-Z0-9_]+",k) for k in [table,*items])
        names+=" ".join([table,*items])+" "
    offsets.extend(len(names).to_bytes(2,"little"))
    directory="".join(f"\\x{k:02x}" for k in offsets)
    return (f'const AT_WIRE_INDEX: Slice[u8]=b"{directory}"\n'
            f'const AT_WIRE_NAMES: Slice[u8]=b"{names}"\n')

def validate(tree):
    assert Path("wire.lsrk").read_text().startswith(declarations(tree))
    table=(tree/"apple/link_table.rs").read_text().split("($emit:ident)",1)[1]
    names=re.findall(r"\b(\w+)\s*=>\s*\w+\s*\[",table)
    assert len(names)==13
    keys=" ".join(names)+" "
    assert len(keys)<=128
    assert f'const AT_LINK_KEYS: Slice[u8]=b"{keys}"' in Path("wire_registry.lsrk").read_text()
