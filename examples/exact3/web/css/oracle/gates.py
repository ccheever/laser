"""Link the adapter methods with small host fixtures, then bypass each new K call."""
from pathlib import Path as P
import hashlib, json


def gates(work, run):
    def between(text, start, stop):
        return text[text.index(start):text.index(stop, text.index(start))]

    sheet=P("oracle/adapter/sheet.rs").read_text()
    motion=P("oracle/adapter/motion.rs").read_text()
    methods=between(sheet,"pub(crate) fn can_share_class","pub(crate) fn dynamic_style_ids")
    methods+="impl Sheet {"+between(sheet,"pub(crate) fn finalize(","pub(crate) fn snapshot_uses")
    methods+=between(sheet,"pub(crate) fn finalize_files","fn pack(")
    methods+="fn init(flags:u32,assets:&mut file_map::Files,inputs:&mut file_map::Files)->Result<(),String>{\nlet app=();\n"
    methods+=between(motion,"let request = k::","\n}")
    methods+="\n"+between(motion,"fn publish(","pub(crate) fn runtime")
    gates=["view_share","requests","view_site","publish","motion_request","motion_publish"]
    for name in gates:
        call="k::web_css_"+name
        assert methods.count(call+"(")==1
        start=methods.index(call+"(")
        end=methods.index(".unwrap()",start)+len(".unwrap()")
        replacement=f'(if std::env::args().nth(1).as_deref()==Some("{name}") {{0}} else {{{methods[start:end]}}})'
        methods=methods[:start]+replacement+methods[end:]
    trace=next(json.loads(s) for s in P("oracle/traces.txt").read_text().splitlines() if s.startswith('["trace"'))
    _,css,_,_,_,_,source,start,want,lo,hi,_=trace
    assert css=="x"
    js=next(bytes.fromhex(s.split()[3]) for s in P("oracle/motion.txt").read_text().splitlines() if s.startswith("emit 7 4 "))
    site=next(s.split() for s in P("oracle/site.txt").read_text().splitlines() if s.startswith("196614 0 0 1 "))
    (work/"js.bin").write_bytes(js)
    (work/"file_map.rs").write_bytes(P("../shared/adapter/file_map.rs").read_bytes())
    vectors=f"""
    let EXPECTED_SITE=({site[4]}, {site[5]}, {site[6]});
    let SOURCE: &[u8]=&{list(source.encode())};
    let WANT: &[u8]=&{list(want.encode())};
    let START={start};
    let UPDATED={lo}..{hi};
    let DIGEST: &[u8]=&{list(hashlib.sha256(b"abc").digest())};
    """
    case=(P("oracle/gates.rs").read_text().replace("// INSERT_ADAPTER",methods)
          .replace("// INSERT_VECTORS",vectors))
    (work/"gates.rs").write_text(case)
    run("rustc","--edition=2021","gates.rs","-L",".","-lstatic=webcss","-o","gates",cwd=work)
    assert run(work/"gates").strip()=="matched"
    for name in gates:
        result=run(work/"gates",name,reject=True)
        assert "assertion" in result and "oracle mismatch" in result,(name,result[-500:])
    return gates
