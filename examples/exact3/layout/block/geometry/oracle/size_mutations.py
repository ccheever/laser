"""Representative stock and seeded cases, plus every refused input."""
from collections import defaultdict
from pathlib import Path
from build import tmp, join
from sizing_check import tests, sources, run_rows
from replay import execute
import struct

changes={
    "fixed priority": ("if fixed.present:", "if not fixed.present:"),
    "fixed definite": ("a.definite=fixed.definite", "a.definite=not fixed.definite"),
    "skip bounds": ("if not skip_bounds:", "if skip_bounds:"),
    "zero minimum": ("and not lb_zero_px(low)", "and lb_zero_px(low)"),
    "minimum": ("a.minimum=min_res.value.raw", "a.minimum=0"),
    "maximum": ("a.maximum=max_res.value.raw", "a.maximum=0"),
    "size ignored": ("if skip or l.tag", "if not skip or l.tag"),
    "stretch": ("b: low),b: high", "b: low),b: 0"),
    "gutter": ("b: g.top)", "b: 0)"),
    "padding": ("a: pad.inline_low,b: brd.inline_low","a: pad.inline_low,b: 0"),
    "transfer orientation": ("inline_target!=la_writing_mode_is_vertical", "inline_target==la_writing_mode_is_vertical"),
    "ratio height": ("h.size=lb_some(lb_clamp_size(n: height,", "h.size=lb_some(lb_clamp_size(n: 0,"),
    "grows": ("and not lb_scrollable(s.overflow.first)", "and lb_scrollable(s.overflow.first)"),
    "ratio error": ("return lb_diagnostic(preferred.diagnostic)", "return lb_diagnostic(0)"),
    "keyword": ("if keyword and not sp.fixed_inline.present:", "if not keyword and not sp.fixed_inline.present:"),
    "invalid percentage": ("(l.word&0x7fffffff)>=0x7f800000", "(l.word&0x7fffffff)>0x7f800000"),
    "missing basis": ("if not b.present and l.tag==LA_LENGTH_VALUE_CALC", "if b.present and l.tag==LA_LENGTH_VALUE_CALC"),
    "decimal": ("la_authored_percentage_against(p: l.percent,basis: basis.raw)", "la_authored_percentage_against(p: l.percent,basis: 0)"),
    "comparison": ("if a<b: return a\n\t\treturn b", "if a>b: return a\n\t\treturn b"),
    "comparison max": ("if a>b: return a\n\t\treturn b", "if a<b: return a\n\t\treturn b"),
    "clamp": ("let low=f64_from_bits(first[pos])", "let low=f64_from_bits(accum[pos])"),
    "sum": ("if tag==4: return a+b", "if tag==4: return a-b"),
    "difference": ("if tag==5: return a-b", "if tag==5: return a+b"),
    "product": ("if tag==6: return a*b", "if tag==6: return a+b"),
    "quotient": ("return a/b\n", "return a*b\n"),
    "length keyword error": ("return lb_invalid(LU_NEEDS_INTRINSIC)", "return lb_invalid(LU_NAN_INPUT)"),
}


def mutations():
    source=join(sources)
    data=(tmp/"metrics.bin").read_bytes()
    groups=defaultdict(list)
    for row in run_rows(data):
        groups[(row[-84],len(row))].append(row)
    picked=[]
    for (diagnostic,length),rows in groups.items():
        limit=50 if length<=548 else 3
        picked.extend(rows if diagnostic else rows[::max(1,len(rows)//limit)][:limit])
    # Keep rare automatic content minima and actual comparison inputs.
    all_rows=list(run_rows(data))
    for predicate in (lambda r:r[-8]!=0,lambda r:r[-4]!=0,lambda r:r[424]!=0):
        hit=[r for r in all_rows if predicate(r)]
        picked.extend(hit[::max(1,len(hit)//12)][:12])
    picked.extend(r for r in all_rows if r[424] and len(r)<=772)
    probe,n=tests(picked)
    print("sizing samples",len(picked),n,flush=True)
    result={}
    for name,(old,new) in changes.items():
        assert source.count(old)==1, (name,source.count(old))
        print(name,flush=True)
        r=execute("sizechange",source.replace(old,new)+probe,n,True)
        result[name]=dict(before=old,after=new,failed=r["failed"])
    return result


if __name__=="__main__":
    mutations()
