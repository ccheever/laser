from group import *
from source import *
imports=join(['vendor/base/'+m+'.lsrk' for m in ['fields','cursor','number','text','radix','pull']]+['engine/engine.lsrk'])+'\n'+production('styles')+'\n'

def extra():
    mods=files(True)
    s=mods['controls/mod.rs'].replace('let mut page = Page::default();','if std::env::args().len()>1{return String::new();} let mut page = Page::default();',1)
    assert 'args().len()' in s
    mods['controls/mod.rs']=s
    exe=compile_oracle('controls_native',read('native'),mods,['controls'])
    result=json.loads(run(exe))
    assert b'control renderer bypass' in run(exe,'skip',failure=True)
    result['bypass_refused']=True
    return result

def suite(data):
    src=[(folder/'replay.lsrk').read_text()]
    for i,(tag,*args) in enumerate(data):
        if tag=='page':
            e,p,x,extra,t,n,html=args
            call=f'lct_test_page(events: {words(e)}, p: {words(p)}, x: {words(x)}, extras: {words(extra)}, text: {raw(bytes(t))}, count: {n}, expected: {raw(html)})'
        elif tag=='axis':
            rev,low,high,content,n=args
            a,b=content or (0,0)
            call=f'lc_controls_read_axis_extent(reversed: {str(rev).lower()}, size: 31, left: 3, right: 5, low: {low}, high: {high}, present: {str(bool(content)).lower()}, first: {a}, last: {b})=={n}'
        elif tag=='write':
            rows,s=args
            call=f'lct_test_write(rows: {words(rows)}, expected: {raw(s)})'
        elif tag=='size':
            x,n=args
            call=f'lc_controls_families_size({x})== {n}'
        else:
            kind=['client','effect','keyword'].index(tag)
            index=code=0
            s=''
            if kind: index,row=args
            else: s,code,row=args
            call=f'lct_test_row(kind: {kind}, index: {index}, s: {raw(s)}, code: {code}, expected: {words(row)})'
        src.append(f'pub fn test_lc_controls_{i}() -> bool:\n\tfacets fuel\n\treturn {call}\n')
    return '\n'.join(src)

faults={
 'bad unit':('if bad: return -4','if bad: return -5'),
 'client size':('if n!=6: return -5','if n!=5: return -5'),
 'count span':('if kind==0: n+=1','if kind==1: n+=1'),
 'sizes':('if units%64==0','if units%64!=0'),
 'union':('i<2 and a[i]<b[i]','i<2 and a[i]>b[i]'),
 'reversal':('lc_engine_axis_extent(reversed:, size:,','lc_engine_axis_extent(reversed: not reversed, size:,'),
 'axis':('as_i32(index/108)','as_i32(index/107)'),
 'keyword':('b"flex-basis:", edit dst:','b"flex-basic:", edit dst:'),
 'translation':('b"translate:"','b"transform:"'),
 'effect':('if row[4]==5:', 'if row[4]==4:'),
 'frame delimiter':('if i!=0 and not base_append(s: b";",','if i==0 and not base_append(s: b";",'),
}
verify('controls',modules,suite,faults,extra,imports)
