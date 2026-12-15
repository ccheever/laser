from collections import defaultdict
from build import tmp, join
from replay import execute
from sizing_check import tests
from value_check import values, files

changes={
    "block bounds": ("first: m.min_block,second: m.max_block","first: m.max_block,second: m.min_block"),
    "column width": ("m.size_inline=width","m.size_inline=0"),
    "column definite": ("m.definite_inline=1\n\tm.max_inline", "m.definite_inline=0\n\tm.max_inline"),
    "column cap": ("m.max_block=LU_MAX","m.max_block=0"),
    "clamp": ("lb_min(a: n,b: upper)","lb_max(a: n,b: upper)"),
    "clamp axis": ("axis==0: return lb_clamp_size","axis!=0: return lb_clamp_size"),
    "used natural": ("if has==0: return natural","if has==0: return size"),
    "grow": ("if grows!=0: return lb_max", "if grows==0: return lb_max"),
    "inner bound": ("lu_sub(a: m.size_inline,b: m.edges_inline)","lu_add(a: m.size_inline,b: m.edges_inline)"),
    "missing inner": ("m.has_size_block==0: return lb_absent()", "m.has_size_block==0: return lb_some(0)"),
    "collapse": ("m.edges_block==m.start_y and","m.edges_block!=m.start_y and"),
    "empty": ("m.edges_block==0 and lb_metrics_used","m.edges_block!=0 and lb_metrics_used"),
    "fixed max": ("if m.has_size_inline==0: high=", "if m.has_size_inline!=0: high="),
    "contribution min": ("LA_SIZE_KEYWORD_MIN_CONTENT: high=low", "LA_SIZE_KEYWORD_MIN_CONTENT: low=high"),
    "contribution max": ("LA_SIZE_KEYWORD_MAX_CONTENT: low=high", "LA_SIZE_KEYWORD_MAX_CONTENT: high=low"),
    "minimum bound": ("if lower.present: low=", "if not lower.present: low="),
    "maximum bound": ("if upper.present: high=", "if not upper.present: high="),
    "preferred": ("if preferred.present: base=preferred.raw","if preferred.present: base=0"),
    "natural error": ("width: 0,definite: false,diagnostic: r.diagnostic","width: 0,definite: false,diagnostic: 0"),
    "min offer": ("LA_AVAILABLE_MIN_CONTENT: base=intrinsic.min_content","LA_AVAILABLE_MIN_CONTENT: base=intrinsic.max_content"),
    "definiteness": ("preferred.present or offer.present or m.definite_inline!=0", "m.definite_inline!=0"),
    "fit offer": ("lb_clamp_size(n: offer.raw,lower: sizes.min_content", "lb_clamp_size(n: 0,lower: sizes.min_content"),
    "signed side": ("bottom: b.raw, left: l.raw","bottom: 0, left: l.raw"),
    "margin diagnostic": ("diagnostic: t.diagnostic, values: zero", "diagnostic: 0, values: zero"),
    **{edge+" trim":(f"if (trimmed&{1<<i})!=0: sides.{edge}=0",f"if (trimmed&{1<<i})==0: sides.{edge}=0")
       for i,edge in enumerate(["top","right","bottom","left"])},
}


def mutations():
    rows=defaultdict(list)
    for row in values((tmp/"values.bin").read_bytes()):
        rows[(row[4],row[-84])].append(row)
    sample=[]
    for (tag,status),items in rows.items():
        limit=100 if tag in (6,7,13) else 26
        sample.extend(items[::max(1,len(items)//limit)][:limit])
    code,n=tests(sample)
    source=join(files)
    result={}
    for name,(before,after) in changes.items():
        assert source.count(before)==1,(name,source.count(before))
        print(name,flush=True)
        r=execute("changedvalue",source.replace(before,after)+code.replace("lb_metric_check","lb_value_check"),n,True)
        result[name]=dict(before=before,after=after,failed=r["failed"])
    return result


if __name__=="__main__":
    mutations()
