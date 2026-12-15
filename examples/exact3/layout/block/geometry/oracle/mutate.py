"""Use complete vectors for the positive test, representatives for mutation."""
from collections import defaultdict
from replay import execute, generate, library

changes = {
    "axis map": ("inline_low: 3,inline_high: 1", "inline_low: 1,inline_high: 3"),
    "sideways": (" or mode==LA_WRITING_MODE_SIDEWAYS_RL"," or mode==LA_WRITING_MODE_SIDEWAYS_LR"),
    "read top": ("i==0: return s.top","i==0: return s.left"),
    "logical pair": ("first: size.height,second: size.width","first: size.width,second: size.height"),
    "physical pair": ("width: block_size,height: inline_size","width: inline_size,height: block_size"),
    "final size": ("lb_physical_size(mode:,inline_size:,block_size:)","lb_physical_size(mode:,inline_size: 0,block_size:)"),
    "origin": ("b: block_start),b: child_width","b: block_start),b: 0"),
    "static point": ("child_width: rect_width","child_width: 0"),
    "orthogonality": ("vertical(parent)!=", "vertical(parent)=="),
    "relative delta": ("a: 0,b: delta.x","a: 1,b: delta.x"),
    "child basis": ("first: basis.second,second: basis.first", "first: basis.first,second: basis.second"),
    "child clearance": ("let missing=LaOptionalUnit(present: false", "let missing=LaOptionalUnit(present: true"),
    "child ids": ("let absent=LaOptionalId(present: false", "let absent=LaOptionalId(present: true"),
    "child fixed": ("let unlocked=LaFixed(present: false", "let unlocked=LaFixed(present: true"),
    "child definite": ("let unlocked=LaFixed(present: false,raw: 0,definite: false","let unlocked=LaFixed(present: false,raw: 0,definite: true"),
    "child root": ("neither,layout_root: false", "neither,layout_root: true"),
    "child offset": ("has_bfc_offset: false,bfc_offset: LaLayoutPoint", "has_bfc_offset: true,bfc_offset: LaLayoutPoint"),
    "child fragmentainer": ("exclusions: absent,has_fragmentainer: false", "exclusions: absent,has_fragmentainer: true"),
    "child context": ("result.new_formatting_context=true","result.new_formatting_context=false"),
    "fallback": ("basis.second,fallback: result.available.second","basis.second,fallback: available.first"),
    "join": ("b: b.negative","b: 0"),
    "margin": ("a: b,b: 0),negative:", "a: b,b: 1),negative:"),
    "sum": ("a: s.positive,b: s.negative","a: s.positive,b: 0"),
    "fixed": ("or position==LA_POSITION_FIXED","or position==LA_POSITION_STATIC"),
    "isolation": ("align_content!=LA_ALIGN_CONTENT_NORMAL","align_content==LA_ALIGN_CONTENT_NORMAL"),
    "columns": ("if replaced or not (count or width)", "if not (count or width)"),
    "scroll": ("axis==LA_OVERFLOW_HIDDEN", "axis==LA_OVERFLOW_CLIP"),
    "solver": ("return LA_SOLVER_GRID","return LA_SOLVER_TABLE"),
    "inline": ("return clear==LA_CLEAR_SIDE_NONE","return clear!=LA_CLEAR_SIDE_NONE"),
    "point": ("return LaLayoutPoint(x:,y:)","return LaLayoutPoint(x: y,y: x)"),
    "translation": ("a: p.x,b: d.x","a: p.x,b: d.y"),
    "float": ("LA_FLOAT_SIDE_INLINE_START: return direction==LA_DIRECTION_LTR","LA_FLOAT_SIDE_INLINE_START: return direction!=LA_DIRECTION_LTR"),
    "clear": ("LA_CLEAR_SIDE_RIGHT: return not on_left","LA_CLEAR_SIDE_RIGHT: return on_left"),
}


def mutations(data):
    sets=defaultdict(list)
    for p in range(0,len(data),112):
        sets[data[p]].append(data[p:p+112])
    sample=b"".join(row for tag,rows in sets.items() for row in
                    (rows if len(rows)<350 else rows[::max(1,len(rows)//30)]))
    tests=generate(sample,112*160,"lb_geo_check")
    results={}
    for name,(old,new) in changes.items():
        assert library.count(old)==1,name
        print(name,flush=True)
        r=execute("changed",library.replace(old,new)+tests,tests.count("pub fn test_"),True)
        results[name]=dict(before=old,after=new,failed=r["failed"])
    return results


if __name__=="__main__":
    from build import tmp
    mutations((tmp/"geometry.bin").read_bytes())
