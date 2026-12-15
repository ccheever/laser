from run import suite,workspace
import hashlib,re

def observations(src):
    # Observe the *caller's* answers. The general solver can still return a
    # correct tree when the fast path is completely bypassed.
    path=src/"lib.rs"
    code=path.read_text()
    for expr,probe in [
        ("self.try_resume(saved)",'eprintln!("lb-answer resume {}",answer);'),
        ("simple_inline::try_answer_cold_block(kind, ctx, cold, budget)",
         'eprintln!("lb-answer cold {} {} {} {}",ctx.node.index,answer.is_some(),budget.spent,budget.remaining);')]:
        assert code.count(expr)==1
        code=code.replace(expr,'{let answer='+expr+';'+probe+'answer}')
    path.write_text(code)
def trace(data):
    return re.findall(rb"lb-answer [^\n]+",data)
def compare(expected,actual):
    assert expected==actual,"wrong reuse decisions or charges"

def bypass(label,link):
    src=workspace(label)/"layout/block/src"
    observations(src)
    p=src/"resume.rs"
    original=p.read_text()
    args=["--test","wave8","block_resume_and_simple_patch_match_fresh_and_bound_work"]
    result={}
    stats,data=suite(label,"block",link,args)
    good=trace(data)
    assert stats["passed"]==1 and good
    if link:compare(bypass.stock,good)
    else:bypass.stock=good
    for name,cond in (("reuse","true"),("bookmark","input[0]==1"),("cold","input[0]==10")):
        result[name]={"false":hashlib.sha256(b"\\n".join(good)).hexdigest()}
        if link:
            at=original.index("{",original.index("fn reuse("))+1
            p.write_text(original[:at]+"if "+cond+"{return [0;16];}"+original[at:])
        stats,data=suite(label,"block",link,args)
        observed=trace(data)
        if link:
            try:compare(good,observed)
            except AssertionError:pass
            else:raise AssertionError(("skip survived",name,len(good)))
        result[name]["true"]=hashlib.sha256(b"\\n".join(observed)).hexdigest()
    if link:p.write_text(original)
    result["factory"]={}
    for skip in ("false","true"):
        bad=bool(link) and skip=="true"
        if bad:
            p.write_text(original[:at]+"if input[0]==9{return [2;16];}"+original[at:])
        stats,output=suite(label,"block",link,["--lib","a_measured_block_frame_has_no_raw_text_cursor"],expect_failure=bad)
        if bad:assert b"panicked at" in output
        assert stats["passed"]+stats["failed"]==1
        result["factory"][skip]=stats["passed"]
    if link:p.write_text(original)
    return result
