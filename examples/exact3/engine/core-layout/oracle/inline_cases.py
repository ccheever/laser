"""Extract style routing and settled line transitions from the original inline tests."""
from pathlib import Path
from collections import defaultdict
import os, re, subprocess, json, struct

def capture(tree, work):
    assert Path(os.environ["CARGO_TARGET_DIR"]).resolve()!=(work/"package-target").resolve()
    module=tree/"engine/core-layout/src/inline.rs"
    rust=Path(os.environ["RUST_TREE"])/"engine/core-layout/src"
    source=(rust/'inline.rs').read_text()
    original=module.read_text()
    assert original.startswith(source)
    tests=module.with_name("inline_tests.rs")
    assert tests.read_bytes()==(rust/tests.name).read_bytes()
    names=re.findall(r"#\[test\]\s+fn (\w+)\(", tests.read_text())
    assert len(names)==len(set(names))>0
    def wrap(s,fn,after):
        a=s.index("{",s.index("fn "+fn+"("))+1
        b=s.index("\n    }",a)
        return s[:a]+"\n        let answer=(|| {"+s[a:b]+"\n        })();\n"+after+"\n        answer"+s[b:]
    # The ID distinguishes multiple drivers in one case, independent of addresses.
    s=original.replace("pub(crate) struct InlineState {","pub(crate) struct InlineState {\n    sequence: u32,")
    s=s.replace("            shaper,\n            native_hyphens:", """            sequence: line_serial(),
            shaper,
            native_hyphens:""")
    s=wrap(s,"is_tier2_text","""
        use exact_core::style_ir::{StylePropId, StyleValue};
        let mode = self.inline.as_ref().and_then(|i| i.native_hyphens);
        let keyword = match style.extension(StylePropId::HYPHENS) {
            Some(StyleValue::Keyword(v)) => v as u32,
            _ => 65536,
        };
        println!("!policy {} {} {} {} {} {}", kind as u32,self.inline.is_some() as u32,
            cfg!(any(exact_tier2_text,test)) as u32,mode.map_or(65536,u32::from),keyword,answer as u32);
""")
    s=wrap(s,"record_inline_lines","""
        if let Some(i)=self.inline.as_ref() {
            trace_line(i, if lines.is_some() {1} else {2},self.txn_active,slot,lines.unwrap_or_default().0);
        }
""")
    for op,name in enumerate(["commit_inline","rollback_inline"],3):
        s=wrap(s,name,"""
        if let Some(i)=self.inline.as_ref() {
            trace_line(i,OP,false,SlotId::initial(0),0);
            for &id in i.lines.keys() {trace_line(i,0,false,id,0);}
        }
""".replace("OP",str(op)))
    s=s.replace("let lines_id = *inline.lines.get(&id)?;", "trace_line(inline,0,false,id,0);\n        let lines_id = *inline.lines.get(&id)?;")
    s+="""
fn line_serial() -> u32 {
    static SERIAL: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
    SERIAL.fetch_add(1,core::sync::atomic::Ordering::Relaxed)
}
fn trace_line(i:&InlineState, op:u32, txn:bool, key:SlotId, id:u32) {
    let now = if op<3 {i.lines.get(&key).copied()} else {None};
    println!("!lines {} {} {} {} {} {} {} {} {} {}",i.sequence,op,txn as u32,
        key.slot,key.generation,id,now.is_some() as u32,now.unwrap_or_default().0,
        i.lines.len(),i.lines_before.is_some() as u32);
}
"""
    cmd=["cargo","test","--offline","--locked","-p","exact-core-layout","--lib",
         "inline::tests::","--","--nocapture","--test-threads=1"]
    try:
        module.write_text(s)
        with (work/"inline-harvest.log").open("w") as f:
            subprocess.run(cmd,cwd=tree,check=True,stdout=f,stderr=subprocess.STDOUT)
    finally:
        module.write_text(original)
    log=(work/"inline-harvest.log").read_text()
    captures={}
    for part in log.split("test inline::tests::")[1:]:
        name=part.split(" ...",1)[0]
        assert name in names and name not in captures,name
        owners=defaultdict(list)
        policies=[]
        for kind,row in re.findall(r"!(policy|lines) ([0-9 ]+)",part):
            values=[int(x) for x in row.split()]
            if kind=="policy":
                assert len(values)==6
                policies.append(values)
            else:
                assert len(values)==10
                owners[values[0]].append(values[1:])
        assert policies or owners, name
        captures[name]=dict(policy=policies,lines=list(owners.values()))
    assert sorted(captures)==sorted(names),(sorted(captures),sorted(names))
    assert any(row[0]==4 for data in captures.values() for owner in data["lines"] for row in owner)
    return captures

def rows_literal(rows):
    body=b"".join(struct.pack("<"+"I"*len(row),*row) for row in rows)
    return 'b"'+''.join(f"\\x{byte:02x}" for byte in body)+'"'

def line_cases():
    cases=json.loads(Path('oracle/inline_cases.json').read_text())
    body=Path('oracle/lines_replay.lsrk').read_text()
    for n,case in enumerate(cases.values()):
        body+=f'\npub fn test_cl_inline_case_{n}() -> bool:\n\tfacets fuel, no_gc\n'
        if case['policy']:
            body+=f'\tif not cl_test_policy({rows_literal(case["policy"])}): return false\n'
        for rows in case['lines']:
            body+=f'\tif not cl_test_lines({rows_literal(rows)}): return false\n'
        body+='\treturn true\n'
    return body

def owner_source():
    return Path("line_types.lsrk").read_text()+"\n"+Path("linemap.lsrk").read_text().split("\n",1)[1]

def suite():
    return owner_source()+"\n"+Path("paragraph.lsrk").read_text()+"\n"+line_cases()

if __name__=="__main__":
    work=Path(os.environ["work"])
    cases=capture(work/"ref",work)
    recorded=json.loads(Path("oracle/inline_cases.json").read_text())
    assert cases==recorded, [k for k in cases if cases[k]!=recorded.get(k)]
    print(json.dumps(dict(cases=len(cases), routing=sum(len(v["policy"]) for v in cases.values()),
                          transitions=sum(sum(map(len,v["lines"])) for v in cases.values()))))
