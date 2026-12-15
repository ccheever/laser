from group import *

oracle=Path('styles/oracle')
support=(oracle/'pack.rs').read_text()

def suite(data):
    src=(oracle/'replay.lsrk').read_text()
    seen=set()
    for i,(nodes,props,extra,text,plain,shell,calc,changes) in enumerate(data):
        if len(changes)>1:
            src+=f'\npub fn test_lc_sorted_{i}() -> bool:\n\tfacets fuel\n\treturn lcs_sorted({words(props[:6*len(changes)])})\n'
        for j,(flags,alts,fixed) in enumerate(changes):
            row=props[6*j:6*j+6]
            x=extra[row[4]:row[4]+row[5]]
            row[4]=0
            key=tuple(row+x)
            if key in seen: continue
            seen.add(key)
            src+=f'\npub fn test_lc_change_{i}_{j}() -> bool:\n\tfacets fuel\n\treturn lcs_changes(data: {words(row)}, extra: {words(x)}, answer: {words(alts)}, fixed: {words(fixed)}, flags: {flags})\n'

        for j,html in enumerate([plain,shell,calc]):
            if j==2 and html==shell: continue
            src+=f'\npub fn test_lc_style_{i}_{j}() -> bool:\n\tfacets fuel\n\treturn lcs_check(nodes: {words(nodes)}, props: {words(props)}, extra: {words(extra)}, text: {raw(bytes(text))}, expected: {raw(html)}, shell: {str(j>0).lower()}, calc: {str(j==2).lower()})\n'
    return src

def extra():
    adapter=(oracle/'adapter.rs').read_text().replace('let mut t = Tree::default();',
        'if std::env::args().len()>1 { return String::new(); } let mut t = Tree::default();')
    body=(oracle/'native.rs').read_text().replace('fn main() {',"""fn main() {
        let n=document::control_document();
        assert_eq!(lc_styles::render(&n,true,true),n.browser_html_as(true),"render bypass");
    """)
    code=support+"\nuse k as lc;\nmod lc_styles {"+adapter+support+"}\n"+body
    exe=compile_oracle('styles_native',code,libraries=['styles'])
    result=json.loads(run(exe))
    assert b'render bypass' in run(exe,'skip',failure=True)
    result['bypass_refused']=True
    return result

faults={
 'replacement':('rows[6*mid]<item[0]','rows[6*mid]<=item[0]'),
 'alternatives':('magnitude<6','magnitude<7'),
 'percent classification':('p[2]%25!=0','p[2]%25==0'),
 'property name':('b"width"','b"wodth"'),
 'vertical alignment':('b"text-top"','b"text-bottom"'),
 'fractional units':('den=64','den=32'),
 'track repetition':('b"auto-fit"','b"auto-fill"'),
 'percent wrapping':('calc and lcs_quantity','false and lcs_quantity'),
 'attribute':('data-natural','data-artificial'),
 'text escaping':('b"&lt;"','b"&gt;"'),
 'node order':('n: as_i32(index)','n: as_i32(index)+1'),
}
verify('styles',{},suite,faults,extra,join(['vendor/base/'+m+'.lsrk' for m in ('fields','cursor','number','text')]),support)
