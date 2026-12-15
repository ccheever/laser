"""One source edit per Wasm module. Compilation failure earns no credit."""
from common import *

SEEDS=[
    ("scrollable hidden","axis==LA_OVERFLOW_HIDDEN","axis==LA_OVERFLOW_VISIBLE"),
    ("computed inline","result.first=LA_OVERFLOW_AUTO","result.first=LA_OVERFLOW_CLIP"),
    ("computed block","result.second=LA_OVERFLOW_AUTO","result.second=LA_OVERFLOW_CLIP"),
    ("content sizing floor","la_views_max(a: length, b: 0)","la_views_max(a: length, b: 2)"),
    ("border sizing floor","la_views_max(a: length, b: edges)","length"),
    ("second overflow","la_overflow_is_scrollable(style.overflow.second)","false"),
    ("padding edge","if not la_box_style_is_scroll_container(style): return b","if la_box_style_is_scroll_container(style): return b"),
    ("negative gutter","la_views_max(a: gutter, b: 0)","gutter"),
    ("gutter visibility","if not la_box_style_is_scroll_container(style): return 0","if false: return 0"),
    ("logical axis","physical=axis^1","physical=axis"),
    ("specified size","length:, edges: base","length:, edges: edges"),
    ("ratio box","style.content_ratio or","false or"),
    ("ratio direction","(source==1)==horizontal","(source==0)==horizontal"),
    ("scrollport clamp","a: p.left, b: la_views_max","a: b.left, b: la_views_max"),
    ("scrollport height","start: p.top, end: p.bottom","start: p.top, end: p.top"),
    ("geometry origin","as_i64(scroll.port.x)+as_i64(r.x)","as_i64(r.x)"),
    ("area width","rect.width>0 and","rect.width>=0 and"),
    ("area height","and rect.height>0","and rect.height>=0"),
    ("empty bounds","right: LU_SUM_MIN, bottom: LU_SUM_MIN","right: LU_SUM_MIN, bottom: 999"),
    ("visit count","return c.visits","return c.visits+%1"),
    ("border union","lu_narrow(b.right-%b.left)","lu_narrow(b.right)"),
    ("visual width","x+as_i64(r.width), bottom: y+as_i64(r.height))","x+as_i64(r.height), bottom: y+as_i64(r.height))"),
    ("skip zero area","if not la_has_scrollable_area(r): return false","if false: return false"),
    ("reverse reach boundary","as_i64(start)<as_i64(origin)","as_i64(start)<=as_i64(origin)"),
    ("normal reach boundary","as_i64(length)>as_i64(origin)","as_i64(length)>=as_i64(origin)"),
    ("positioned empty fallback","if w<=0 or h<=0:","if w<0 or h<=0:"),
    ("flow end x","if reverse.x: left=","if not reverse.x: left="),
    ("flow end y","if reverse.y: top=","if not reverse.y: top="),
    ("block end","if bottom>c.bottom: c.bottom=bottom\n\treturn true\n\nfn la_scroll_content_shift","if bottom<c.bottom: c.bottom=bottom\n\treturn true\n\nfn la_scroll_content_shift"),
    ("block shift","c.top=lu_sum(a: c.top, b: shift","c.top=lu_sum(a: c.top, b: 0"),
    ("block end shift","c.bottom=lu_sum(a: c.bottom, b: shift","c.bottom=lu_sum(a: c.bottom, b: 0"),
    ("reverse overflow","if start<low: low=start","if start<low: low=0"),
    ("finish area","if la_has_scrollable_area(r): area=r","if true: area=r"),
    ("paint epoch","s[2]==s[5]","true"),
    ("paint generation","s[4]!=0 and s[2]","true and s[2]"),
    ("paint clip axis","ox=style.overflow.second","ox=style.overflow.first"),
    ("paint visible width","lu_sub(a: right, b: left)","lu_sub(a: right, b: x)"),
    ("paint descendant y","child.y1=la_views_min","child.y1=la_views_max"),
    ("paint stable ties","a[first+2]<a[second+2]","a[first+2]<=a[second+2]"),
    ("paint fragment indices","a[row+2]=piece.index","a[row+2]=0"),
    ("paint none","if display==LA_DISPLAY_NONE:","if false:"),
    ("paint float","s[1]!=LA_FLOAT_SIDE_NONE or","false or"),
    ("paint text","or s[2]!=0: return LA_V_INLINE",": return LA_V_INLINE"),
    ("paint anonymous","if a[11]!=0: return LA_V_ANONYMOUS","if false: return LA_V_ANONYMOUS"),
    ("paint order","order=s[i+3]","order=0"),
    ("absolute order","items!=0 and pos!=LA_POSITION_ABSOLUTE and","items!=0 and true and"),
    ("fixed order","and pos!=LA_POSITION_FIXED: order","and true: order"),
    ("level filter","(positioned or item)","positioned"),
    ("paint isolation","or paint.isolates or","or false or"),
    ("negative z","if z<0: rank=1","if z<0: rank=5"),
    ("positive z","if z>0: rank=5","if z>0: rank=1"),
    ("flow background","phase=0\n\t\tp+=6","phase=5\n\t\tp+=6"),
    ("sticky epoch","if not la_views_current(s): return LA_V_SPACE\n\tif s.len!=9","if false: return LA_V_SPACE\n\tif s.len!=9"),
    ("sticky table","display==LA_DISPLAY_TABLE or","false or"),
    ("sticky row","display==LA_DISPLAY_TABLE_ROW: excluded","false: excluded"),
    ("sticky cell","display==LA_DISPLAY_TABLE_CELL or","false or"),
    ("sticky columns","if s[8]!=0: excluded","if s[8]==0: excluded"),
    ("sticky nested","if a[p+17]!=0 or","if false or"),
    ("sticky inline","or display==LA_DISPLAY_INLINE:","or false:"),
    ("sticky duplicate","a[prev+3]==s[1]","a[prev+3]!=s[1]"),
    ("sticky insets","a[row+23+j]=s[1+j]","a[row+23+j]=0"),
    ("sticky margin","widths[j]=s[2+2*j]","widths[j]=0"),
    ("sticky invalid length","a[2]=s[0]-1","a[2]=s[0]"),
    ("sticky reset","a[p+17]=0","a[p+17]=1"),
    ("sticky scroller","a[p+4]=1","a[p+4]=0"),
    ("sticky port","la_sticky_inset(e: port, b: padding)","port"),
    ("sticky limits","limits=la_sticky_inset(e: natural, b: la_views_sides(s:, i: 13))","limits=natural"),
    ("sticky writing","a[row+31]=a[frame+15]","a[row+31]=0"),
    ("sticky reverse","if reversed: s=la_views_min","if not reversed: s=la_views_min"),
    ("sticky pull","return lu_add(a: pull, b: push)","return push"),
    ("sticky push","return lu_add(a: pull, b: push)","return pull"),
    ("revision","else if revision!=la_views_pair(lo: a[4], hi: a[5]):","else if false:"),
    ("missing root","if not root.present:","if false:"),
    ("growth retry","if result==LA_V_GROW: return result","if result==LA_V_GROW: return LA_V_INVALID"),
    ("scratch limit","if needed>4294967295:","if false:"),
    ("operation guard","action!=a[1] or","false or"),
]

def mutate():
    from concurrent.futures import ThreadPoolExecutor
    original = probe()
    def check(entry):
        i,(name,old,new) = entry
        folder = OUT/"mutations"/str(i)
        folder.mkdir(parents=True,exist_ok=True)
        p = folder/"mutant.lsrk"
        wasm = folder/"mutant.wasm"
        if original.count(old)!=1:
            return name,False,"matched "+str(original.count(old))
        p.write_text(original.replace(old,new))
        try:
            lead.build(p,"wasm32",["-o",wasm])
            r = subprocess.run(["node",HERE/"oracle/wasm.mjs",wasm,OUT/"values.bin",OUT/"projections.bin"],
                               capture_output=True,text=True,timeout=25)
            ok = r.returncode==7 and r.stderr.startswith("mismatch ")
            return name,ok,(r.stdout+r.stderr).strip()
        except Exception as exc:
            return name,False,str(exc)
    results = {}
    failed = []
    with ThreadPoolExecutor(max_workers=2) as pool:
        for name,ok,output in pool.map(check,enumerate(SEEDS)):
            print(name,output,flush=True)
            if ok: results[name]=output
            else: failed.append((name,output))
    assert not failed and len(results)==len(SEEDS),failed
    return results
