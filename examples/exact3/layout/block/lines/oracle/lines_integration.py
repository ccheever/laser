from run import suite,workspace
from pathlib import Path
import re

def bypass(label,link):
    path=workspace(label)/"layout/block/src/line_output.rs"
    source=path.read_text()
    test=Path("lines/oracle/probe.rs").read_text()
    if link:
        for method,key,ret in [("drive","line","[0;32]"),("hash_some","hash","()"),("digest","finish","0"),
                ("store","put","()"),("node","find","LayoutPoint::default()")]:
            i=source.index("{",source.index("fn "+method+"("))+1
            source=source[:i]+f'if SKIP.with(|s|s.get()=="{key}"){{return {ret}}}'+source[i:]
        test=test.replace("DIGEST","p.digest()").replace("STORE","shifts.by_node.store(k,91,8)")
    else:
        test=test.replace("DIGEST","p.hash.finish()").replace("STORE","shifts.by_node.insert(k,point(U::from_raw(91),U::from_raw(8)))")
    source+='\nstd::thread_local!{static SKIP:std::cell::Cell<&\'static str>=const{std::cell::Cell::new("")};}\n'
    path.write_text(source+test+Path("lines/oracle/extra.rs").read_text())
    stats,data=suite(label,"block",link,["--lib"])
    result={}
    for route,skip,n in re.findall(rb"line-bypass (\w+) (\w+) (\d+)",data):
        result.setdefault(route.decode(),{})[skip.decode()]=int(n)
    assert len(result)==5
    # Withdraw the publication request at an actual integration call.
    # The same unedited inline test must observe the lost fragment.
    selection=["--test","block_and_ifc","inline_pieces_commit_together_and_reflow_in_line_order"]
    stats,_=suite(label,"block",link,selection)
    result["piece"]={"false":stats["passed"]}
    if link:
        a=source.index("let req=lb_native::lb_line_piece_request")
        b=source.index(";",a)
        path.write_text(source[:a]+"let req=0"+source[b:])
    stats,data=suite(label,"block",link,selection,expect_failure=bool(link))
    if link:assert b"panicked at" in data and b"tests/block_and_ifc.rs" in data
    result["piece"]["true"]=stats["passed"]
    return result
