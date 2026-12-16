"""Bind the constant descriptor slots to the public Rust function types."""
import json
from pathlib import Path
import shutil

def verify_sources(c, harvest):
    shutil.copy(Path(__file__).with_name("constants.rs"), c.work/"constants.rs")
    c.run(2, "rustc", "--edition=2024", "constants.rs", "-Lnative=abi", "-lstatic=links", "-o", "constants")
    table,*tags=c.run(2,"./constants").splitlines()
    rows=json.loads(table)
    rust=harvest.split("BEGIN_TABLE\n",1)[1].split("END_TABLE\n",1)[0]
    expected=[json.loads(row) for row in rust.splitlines()]
    assert len(rows)==5*128 and len(expected)==8*len(rows)
    transitions=0
    for i,row in enumerate(rows):
        assert len(row)==18 and row[:11]==expected[8*i], (i,row,expected[8*i])
        for op,child in enumerate(row[11:]):
            assert 0<=child<len(rows), (i,op,child)
            want=expected[8*i+1+op]
            assert rows[child][:11]==want, (i,op,child,rows[child][:11],want)
            transitions+=1
    c.rungs["2"][-1].update(source_rows=len(rows),transitions=transitions)
    return f"const SOURCE_ROWS: [[u32; 18]; {len(rows)}] = {table};\n",tags

def wiring(c):
    rows,tags=c.source_constants
    normal,tab,desc,shape=map(json.loads,tags)
    columns=""
    for name,row in [("COLUMNS",normal),("TAB_COLUMNS",tab)]:
        store,kind,flags,state,admit,publish=row
        assert store==kind==flags==state==publish==0
        callback=["admit","admit_tabbed"][admit]
        columns+=f"""pub const {name}: ColumnLink = ColumnLink {{
    store: &Link {{ line: unset_line, ..link(exact_num::push_js) }},
    kind: carried_kind, flags, state, admit: {callback}, publish,
}};
"""
    # Preserve every untouched slot. Only the two selected callbacks
    # specialize over ROWS, which Rust requires to be a const generic.
    prior=list(range(1,10))
    def edit(row):
        changed=[]
        assert len(row)==len(prior)
        for i,(before,after) in enumerate(zip(prior,row)):
            if before!=after:
                changed.append({
                    (5,0): "descriptions: Some(&DescriptionMargins { accepts: crate::tags::conditional_scope, mount: crate::tags::mount })",
                    (0,0): "shape: check::<false, ROWS>",
                    (2,0): "lower: lower::<ROWS>",
                    (7,10): "", (8,10): "",
                }[i,after])
        return ", ".join(filter(bool,changed))
    assert desc[7:]==[8,9] and shape[7:]==[10,10]
    regions=f"""impl crate::RegionLinks {{
    pub const fn with_descriptions(self) -> Self {{ Self {{ {edit(desc)}, ..self }} }}
    pub(crate) const fn with_rows<const ROWS: u32>(self) -> Self {{ Self {{ {edit(shape)}, ..self }} }}
}}
"""
    return columns, regions, rows
