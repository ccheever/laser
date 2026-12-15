from pathlib import Path
from build import tmp,join
from replay import execute
from sizing_check import tests
from vertical_check import split,files

changes={
    "horizontal skip": ("if mode==LA_WRITING_MODE_HORIZONTAL_TB: n=0","if mode!=LA_WRITING_MODE_HORIZONTAL_TB: n=0"),
    "direct static": ("rect_width: as_i32(data[p+2])","rect_width: 0"),
    "placed size": ("child_width: size.width","child_width: 0"),
    "child offset": ("offset: origin,size:","offset: logical,size:"),
    "forward order": ("p: p+18+12*j","p: p+18+12*(count-1-j)"),
    "containing block": ("has_containing_block: data[p+4]!=0","has_containing_block: false"),
    "fixed child": ("child_position: data[p+11]","child_position: LA_POSITION_ABSOLUTE"),
    "key": ("dst[q]=f.node.index","dst[q]=f.node.index+1"),
    "border": ("border: lb_v_sides(data:,p: p+9)","border: lb_zero_sides()"),
    "gutter": ("gutter: lb_v_sides(data:,p: p+13)","gutter: lb_zero_sides()"),
    "low edge": ("lb_min(a: r.x,b: left)","lb_max(a: r.x,b: left)"),
    "bottom": ("b: child.height","b: 0"),
    "area": ("else if la_has_scrollable_area(r):","else if true:"),
    "physical overflow": ("mode: data[p+8],overflow: axes","mode: 0,overflow: axes"),
    "flow": ("padding: style.border","padding: lb_zero_sides()"),
    "positioned": ("if lb_positioned(data[p+11]):","if false:"),
    "reverse": ("la_writing_reversed_physical_axes(lb_v_writing(data:,p: 1))","LaAxes(x: false,y: false)"),
    "scrollport": ("p: 5,r: result.value.port","p: 5,r: result.value.overflow"),
    "final union": ("bounds=la_scroll_geometry_border_overflow","let discarded=la_scroll_geometry_border_overflow"),
    "publish": ("dst[4]=1","dst[4]=0"),
}


def mutations():
    cases=list(split((tmp/"vertical.bin").read_bytes()))
    code,n=tests(cases)
    extra=Path("geometry/oracle/vertical_private.lsrk").read_text()+code.replace("lb_metric_check","lb_vertical_check")
    source=join(files)
    impl=Path("geometry/vertical.lsrk").read_text()
    assert source.count(impl)==1
    result={}
    for name,(before,after) in changes.items():
        assert impl.count(before)==1, (name,impl.count(before))
        print(name,flush=True)
        r=execute("verticalchange",source.replace(impl,impl.replace(before,after))+extra,n,True)
        result[name]=dict(before=before,after=after,failed=r["failed"])
    return result


if __name__=="__main__":
    mutations()
