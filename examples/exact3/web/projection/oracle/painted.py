from pathlib import Path

def active_module():
    # Keep the owner's plan reader order. These definitions
    # already exist in the lead's joined artifact.
    owner=Path("../active")
    files=[owner/name for name in (owner/"order").read_text().splitlines()
           if name.startswith("vendor/plan/")]
    auth=(owner/"auth.lsrk").read_text()
    start=auth.index("fn web_active_index(")
    pieces=[]
    for p in files:
        text=p.read_text()
        if p.name=="reader.lsrk":
            # Only the bytecode reader. UTF-8 and string readers bring
            # their own copy of the base text exports into this graph.
            text=text[text.index("fn plan_reader_new("):text.index("fn plan_reader_str(")]
        pieces.append(text)
    pieces.extend([auth[start:auth.index("\n\n",start)],(owner/"walk.lsrk").read_text()])
    return "\n".join(pieces)

def references(rust, work):
    body=(rust/"web/src/projection.rs").read_text()
    a=body.index("    use std::collections::BTreeSet;",body.index("fn painted_viewport_reads("))
    b=body.index("    Ok(exact_plan_analysis::viewport_reads::Reads::of_codes(",a)
    start=body.index("fn viewport_inputs(",b)
    end=body.index("fn mounted_live_style_choice(",start)
    (work/"painted_ref.rs").write_text("{\n"+body[a:b]+"    (codes, handlers)\n}\n")
    (work/"viewport_ref.rs").write_text(body[start:end])
    active=(rust/"web/src/active.rs").read_text()
    intervals=[("pub(crate) fn resource_inputs","pub(crate) fn writable"),("pub(crate) fn walk(","pub(crate) fn access(")]
    (work/"walk_ref.rs").write_text("\n".join(active[active.index(x):active.index(y,active.index(x))] for x,y in intervals))

def replay():
    import json,struct
    vectors=[json.loads(line) for line in Path("oracle/painted.jsonl").read_text().splitlines()]
    assert len(vectors)==32
    def literal(row,width):
        return 'b"'+''.join('\\x%02x'%b for b in struct.pack('<'+str(len(row))+width,*row))+'"'
    # Pack each fixture by width, leaving wide ordinals and code spans intact.
    # The K helper takes a slice per row table in shared/plan_view order.
    tests=[]
    for i,rows in enumerate(vectors):
        a,b=[],[]
        bounds=[]
        for j,row in enumerate(rows[:-1]):
            if j==8: continue
            buf=b if j in (1,9,10,11,12) else a
            bounds.extend((len(buf),len(row)))
            buf.extend(row)
        assert len(a)<=256 and len(b)<=96 and len(rows[-1])<=128
        tests.append(f"pub fn test_web_projection_vector_{i}() -> bool:\n\tfacets fuel")
        tests.append("\treturn web_projection_vector(a: "+literal(a,'I')+", b: "+literal(b,'Q')+
                     ", bounds: "+literal(bounds,'B')+", data: "+literal(rows[8],'B')+
                     ", answer: "+literal(rows[-1],'I')+")\n")
    return "\n".join(tests)
