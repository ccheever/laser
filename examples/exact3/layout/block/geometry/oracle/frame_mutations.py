from collections import defaultdict
from pathlib import Path
from build import tmp,join
from frame_check import files,frame_rows
from replay import execute
from sizing_check import tests

changes={
    "clear left": ("clear_left and run.left>0","clear_left and run.left<0"),
    "clear right": ("clear_right and run.right>0","clear_right and run.right<0"),
    "reset peak": ("clear_left and clear_right: peak=0","clear_left or clear_right: peak=0"),
    "clear peak": ("lb_max(a: run.peak,b: sum)","run.peak"),
    "float side": ("if lb_left(side:,direction:):","if not lb_left(side:,direction:):"),
    "float min": ("a: run.sizes.min_content,b: low),max_content: lb_max(a: cleared","a: run.sizes.min_content,b: 0),max_content: lb_max(a: cleared"),
    "float max": ("a: cleared.sizes.max_content,b: sum","a: cleared.sizes.max_content,b: 0"),
    "float peak": ("a: cleared.peak,b: sum","a: cleared.peak,b: 0"),
    "child float": ("if side!=LA_FLOAT_SIDE_NONE: return lb_record", "if side==LA_FLOAT_SIDE_NONE: return lb_record"),
    "separate": ("if separate:","if not separate:"),
    "reset run": ("left: 0,right: 0,peak: 0","left: run.left,right: 0,peak: 0"),
    "child min": ("a: run.sizes.min_content,b: low),max_content: lb_max(a: previous","a: run.sizes.min_content,b: 0),max_content: lb_max(a: previous"),
    "margins": ("b: pair.inline_high","b: 0"),
    "basis": ("let basis=lb_metrics_inner(m:,axis: 0)","let basis=lb_absent()"),
    "column offer": ("if sp.has_fragmentainer and sp.fragmentainer.break_rules==LA_BREAK_RULES_COLUMN_CONTENT:","if sp.has_fragmentainer or sp.fragmentainer.break_rules==LA_BREAK_RULES_COLUMN_CONTENT:"),
    "ignore column": ("if sp.has_fragmentainer and sp.fragmentainer.break_rules==LA_BREAK_RULES_COLUMN_CONTENT:","if false:"),
    "column kind": ("if sp.has_fragmentainer and sp.fragmentainer.break_rules==LA_BREAK_RULES_COLUMN_CONTENT:","if sp.has_fragmentainer and sp.fragmentainer.break_rules!=LA_BREAK_RULES_COLUMN_CONTENT:"),
    "always column": ("if sp.has_fragmentainer and sp.fragmentainer.break_rules==LA_BREAK_RULES_COLUMN_CONTENT:","if true:"),
    "block absent": ("else if m.definite_block!=0:","else if false:"),
    "block inverted": ("else if m.definite_block!=0:","else if m.definite_block==0:"),
    "block present": ("else if m.definite_block!=0:","else if true:"),
    "indefinite offer": ("m.has_size_block!=0 and m.size_block==height","m.has_size_block!=0 or m.size_block==height"),
    "replaced": ("if replaced or orthogonal","if orthogonal"),
    "orthogonal": ("if replaced or orthogonal","if replaced"),
    "intrinsic": ("or lb_intrinsic_keyword(child):",":"),
    "margin error": ("if resolved.diagnostic!=0:", "if resolved.diagnostic==0:"),
    "size error": ("diagnostic: r.diagnostic)","diagnostic: 0)"),
    "kind": ("kind!=LA_CACHE_KIND_MEASURE","kind==LA_CACHE_KIND_MEASURE"),
    "formatting context": ("not sp.new_formatting_context or ",""),
    "fragmentainer": (" or sp.has_fragmentainer or sp.incoming_break"," or sp.incoming_break"),
    "break": (" or sp.incoming_break.present",""),
    "horizontal": (" or sp.writing.mode!=LA_WRITING_MODE_HORIZONTAL_TB",""),
    "display": ("display!=LA_DISPLAY_BLOCK or ",""),
    "ratio": (" or s.has_ratio or columns"," or columns"),
    "columns": (" or s.has_ratio or columns"," or s.has_ratio"),
    "scroll": (" or la_overflow_is_scrollable(s.overflow.second)",""),
    "keyword": (" or lb_intrinsic_keyword(s):",":"),
    "children": (" or children or text:"," or text:"),
    "text": (" or children or text:"," or children:"),
    "charge": ("edit budget:,units: 1","edit budget:,units: 2"),
    "length failure": ("lb_empty_decline(result.diagnostic)","lb_empty_decline(0)"),
    "proof": ("and m.definite_block!=0: proof","and m.definite_block==0: proof"),
    "offset": ("offset=sp.bfc_offset.y","offset=0"),
    "strut": ("var offset=lb_sum(sp.margin_strut)","var offset: i32=0"),
    "publication": ("f.padding=answer.padding","f.padding=answer.border"),
    "failure publication": ("or answer.diagnostic!=0 or slots.len","or slots.len"),
}


def mutations():
    groups=defaultdict(list)
    for r in frame_rows((tmp/"frame.bin").read_bytes()):
        # Keep each shortcut refusal and all child routes in the sample.
        fields=r[4+68:4+100] if r[4]==4 else r[28:48]
        groups[(r[4],r[-100],fields)].append(r)
    sample=[]
    for key,items in groups.items():
        limit=4 if key[0] else 80
        sample.extend(items[::max(1,len(items)//limit)][:limit])
    keywords=[r for items in groups.values() for r in items
              if r[4]==2 and r[224+95*4]==5 and r[224+85*4]==1]
    assert keywords
    sample.extend(keywords[:8])
    # Successful shortcuts are rare and include both offset sources.
    sample.extend(r for items in groups.values() for r in items
                  if r[4]==4 and r[-60]==1 and r[-36:-32]!=bytes(4))
    # The percentage height can determine the auto width via the ratio.
    # Keep both definite and indefinite offers, including column content.
    sample.extend(r for items in groups.values() for r in items
                  if r[4]==2 and r[224+3*4] and r[224+80*4]==2)
    sample=list(dict.fromkeys(sample))
    code,n=tests(sample)
    extra=Path("geometry/oracle/frame_private.lsrk").read_text()+code.replace("lb_metric_check","lb_frame_check")
    source=join(files)
    impl=join(["geometry/intrinsics.lsrk","geometry/empty.lsrk"])
    assert source.count(impl)==1
    result={}
    for name,(before,after) in changes.items():
        assert impl.count(before)==1,(name,impl.count(before))
        print(name,flush=True)
        r=execute("framechange",source.replace(impl,impl.replace(before,after))+extra,n+1,True)
        result[name]=dict(before=before,after=after,failed=r["failed"])
    return result


if __name__=="__main__":
    mutations()
