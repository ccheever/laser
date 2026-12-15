"""Check the input spellings against the pinned schema and the scene file."""
from pathlib import Path
import json
import re

def source(tree):
    scene=json.loads((tree/"scene/tables/scene.json").read_text())
    kernel=json.loads((tree/"kernel/tables/schema.json").read_text())
    groups=scene["uikit_styles"]
    tables=dict(CARRIED=groups["carried"],NATIVE=list(scene["native_style_groups"]),
                IMAGES=groups["images"],HEADING=groups["heading"])
    labels=[r["field"] for r in kernel["styles"]]
    assert [r["bit"] for r in kernel["styles"]]==list(range(len(labels)))
    assert all(re.fullmatch(r"\w+",w) for items in [*tables.values(),labels] for w in items)
    # The three documented catalogue mutations are equivalent only
    # under these schema properties. Fail closed on a changed table.
    assert "border_" not in labels
    assert set(tables["HEADING"]) <= set(tables["CARRIED"]) | set(tables["NATIVE"])
    k="// Input name lists from the pinned scene table. See oracle/scene_tables.py.\n"
    for name,words in tables.items():
        k+=f'const AT_SCENE_{name}: Slice[u8]=b"'+' '.join(words)+'"\n'
    rust="// Static field spellings in schema bit order. K returns the bit.\n"
    rust+=f"pub const STYLE_LABELS:[&str;{len(labels)}]=[\n"
    for i in range(0,len(labels),6):
        rust+="    "+",".join(json.dumps(w) for w in labels[i:i+6])+",\n"
    return k,rust+"];\n"

def validate(tree):
    names,labels=source(tree)
    assert Path('catalogue.lsrk').read_text().startswith(names)
    assert Path('oracle/adapter/views.rs').read_text().endswith(labels)
