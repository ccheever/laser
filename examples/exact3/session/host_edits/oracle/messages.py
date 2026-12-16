"""Check the publication boundary at exact and one-short capacity."""
import runpy


def messages():
    helpers=runpy.run_path("oracle/flow.py")
    lit=helpers["lit"]
    emit=helpers["emit"]
    s=""
    for i,(kind,a,b,detail,want) in enumerate([
        (1,"web","",None,"This session has no accepted source edit to undo on `web`."),
        (2,"web","",None,"The last edit cannot be taken back on `web` because its design file is outside the app's named sources. Revert that edit in source."),
        (3,"host-1","α",None,"The next edit is host-1 at α:99..100. Retry with that edit id."),
        (4,"x","y",None,"x changed after y; re-read or revert it before undoing."),
        (4,"x","y","recover","x changed after y; re-read or revert it before undoing. recover"),
        (5,"undo","TokenSet(Kept)",None,"The host answered `undo` with TokenSet(Kept)"),
        (6,"ios","",None,"`ios` cannot stage a style edit by selection; give a test id"),
        (7,"why","",None,"the style edit requires rollback through the accepted checkpoint: why"),
        (8,"error","",None,"error"),
        (8,"error","","reason","error; reopen the accepted checkpoint: reason"),
        (8,"error","","","error; reopen the accepted checkpoint: "),
    ]):
        n=len(want.encode())
        call=(f"ses_host_refusal(kind:{kind},a:{lit(a)},b:{lit(b)},detail:{lit(detail or '')},"
              f"start:99,end:100,recovery:{str(detail is not None).lower()},edit dst:dst.as_mut_slice()")
        s+=emit(f"message_{i}",[
            f"var dst: FixedArray[u8,{n}]=fixed_new()",
            f"if {call}.take_mut({n-1}))!=-1: return false",
            f"if {call})!={n}: return false",
            f"if not dst.as_slice().eq_at(0,{lit(want)}): return false",
        ])
    return s
