from run import suite,workspace
import os

def bypass(label,link):
    tree=workspace(label)/"layout/block/src"
    if link:
        p=tree/"inline.rs"
        s=p.read_text()
        def inject(s,method,fault):
            i=s.index("{",s.index("fn "+method+"("))+1
            return s[:i]+fault+s[i:]
        s=inject(s,"issue",'if a[0]==7 && skip("classify"){return [1;16];}')
        s=inject(s,"insert",'if skip("put"){return}')
        s=inject(s,"offset",'if skip("find"){return None}')
        p.write_text(s+'\npub(super) fn skip(route:&str)->bool{std::env::var("LB_SKIP").ok().as_deref()==Some(route)}\n')
        p=tree/"lookahead.rs"
        s=inject(p.read_text(),"advance_scan",'if row[0]==2 && crate::inline::skip("sibling"){return [1;16]}')
        a=s.index("assert!(lb_native::lb_inline_passed")
        b=s.index(";",a)+1
        p.write_text(s[:a]+'if !crate::inline::skip("passed"){'+s[a:b]+'}'+s[b:])
    checks={}
    for name in ["classify","put","find","sibling","passed"]:
        args=(["--lib","placing_positioned_boxes_on_a_line_reads_each_sibling_and_atomic_once"] if name in ("sibling","passed")
             else ["--test","block_and_ifc","inline_pieces_commit_together_and_reflow_in_line_order"])
        checks[name]={}
        for skip in ("false","true"):
            os.environ["LB_SKIP"]=name if skip=="true" else ""
            try:
                bad=bool(link) and skip=="true"
                stats,data=suite(label,"block",link,args,expect_failure=bad)
                assert stats["passed"]+stats["failed"]==1
                if bad:assert b"panicked at" in data
                checks[name][skip]=stats["passed"]
            finally:del os.environ["LB_SKIP"]
    return checks
