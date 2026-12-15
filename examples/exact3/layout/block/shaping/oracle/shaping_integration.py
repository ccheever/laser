from run import suite,workspace,tmp
from pathlib import Path
import re
here=Path("shaping/oracle")
def bypass(label,link):
    root=workspace(label)/"layout/block/src"
    with (root/"lib.rs").open("a") as f:
        f.write('\nstd::thread_local!{static SHAPE_SKIP:std::cell::Cell<&\'static str>=const{std::cell::Cell::new("")};}\n')
    routes=[
       ("inline_cache","open","open","return Self{index:Index(vec![0;1081]),slots:Vec::new(),#[cfg(test)]head:None};"),
       ("inline_cache","apply","apply","return [0;1027];"),
       ("inline_cache","close","close","return;"),
       ("inline_cache","mix_text_node","mix","return 0;"),
       ("shaper","dispatch_shape","dispatch","return [0;16];"),
       ("shaper","find","directory","return Some((0,false));"),
       ("shaper","poll_text","text","return Poll::Pending;"),
       ("shaper","fallback","glyphs","return Poll::Ready(ShapedRun{font:input.font,glyphs:Box::default(),unsafe_to_break:None,unsafe_to_concat:None});"),
    ]
    if link:
        for mod,name,route,body in routes:
            p=root/(mod+".rs")
            s=p.read_text()
            i=s.index("{",s.index("fn "+name+"("))+1
            p.write_text(s[:i]+f'if crate::SHAPE_SKIP.with(|s|s.get()=="{route}"){{{body}}}'+s[i:])
        p=root/"shaper.rs"
        s=p.read_text()
        assert s.count("||lb_native::lb_batch_same")==1
        p.write_text(s.replace("||lb_native::lb_batch_same",'||!crate::SHAPE_SKIP.with(|s|s.get()=="same")&&lb_native::lb_batch_same'))
    for mod,stem in (("shaper","shaper"),("inline_cache","cache")):
        with (root/(mod+".rs")).open("a") as f:
            f.write((here/(stem+"_probe.rs")).read_text())
            f.write((here/(stem+"_extra.rs")).read_text())
    stats,data=suite(label,"block",link,["--lib"])
    result={}
    for route,skip,n in re.findall(rb"shaping-bypass (\w+) (\w+) (\d+)",data):
        result.setdefault(route.decode(),{})[skip.decode()]=int(n)
    assert stats["passed"]>=4 and len(result)==9
    return result
