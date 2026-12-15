from group import *
from source import *

def suite(data):
    src=[(folder/'replay.lsrk').read_text()]
    for i,(tag,*row) in enumerate(data):
        if tag=='project':
            a,b,c,d,n,answer=row
            call=f'lce_check(a: {words(a)}, b: {words(b)}, c: {words(c)}, columns: {str(d).lower()}, expected: {n}, answer: {words(answer)})'
        elif tag=='legacy':
            data,expected=row
            x=[v if v<2**31 else v-2**32 for array in data for v in array]
            y=[v if v<2**31 else v-2**32 for v in expected]
            call=f'lce_legacy(v: {words(x)}, a: {len(data[1])}, b: {len(data[2])}, c: {len(data[4])}, d: {len(data[5])}, answer: {words(y)})'
        elif tag=='px':
            call=f'lc_engine_browser_pixels({row[0]})== {row[1]}'
        elif tag=='axis':
            rev,a,b,low,hi,c,n=row
            x,y=c or [0,0]
            call=f'lc_engine_axis_extent(reversed: {str(rev).lower()}, size: 4672, left: {a}, right: {b}, low: {low}, high: {hi}, present: {str(bool(c)).lower()}, first: {x}, last: {y})=={n}'
        elif tag=='dir':
            d,di,w,o,n=row
            call=f'lc_engine_overflow_directions(rtl: true, x: {o}, y: 2, display: {d}, direction: {di}, wrap: {w})=={n}'
        elif tag=='candidates':
            text,m,v=row
            call=f'lce_controls(s: {raw(text)}, mode: {m}, answer: {words(v)})'
        else:
            assert tag=='holds'
            s,g,p,n=row
            call=f'lce_holds(s: {raw(s)}, id: {g}, pos: {p})=={str(n).lower()}'
        src.append(f'pub fn test_lc_engine_{i}() -> bool:\n\tfacets fuel\n\treturn {call}\n')
    return '\n'.join(src)

faults={
    'ascent':('0.8*size','0.75*size'),
    'legacy gap':('if c==9:', 'if c==17:'),
    'glyph tie':('if exp<120','if exp<121'),
    'membership':('if inside or rendered: return 2','if inside and rendered: return 2'),
    'rounding':('units+%32','units+%31'),
    'reverse':('if low<0: start=low','if low<0: start=0'),
    'budget':('state[0]==0','state[0]==1'),
    'gap':('return -6','return -4'),
    'inline':('dst[f]+=8','dst[f]+=4'),
    'content':('e[p+9]+%e[p+13]','e[p+9]+%e[p+12]'),
    'controls':('x==1564','x==1565'),
    'taken':('x==173','x==174'),
}
def extra():
    from overlay import native_check
    return native_check()
verify('engine',modules,suite,faults,extra)
