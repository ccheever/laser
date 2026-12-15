"""Expose private reference bodies verbatim without changing the checkout."""
from pathlib import Path
import re
def extract(tree, work):
    src=tree/'web/src'
    def read(name): return (src/(name+'.rs')).read_text()
    def function(name, fn):
        s=read(name)
        start=s.index('pub(crate) fn '+fn+'(')
        return s[start:s.index('\n}',start)+2]
    ref=read('reach')
    bodies=[
        'mod events {', function('events','replace_once'), '}',
        'mod control_emission {',function('control/emission','parts'),'}',
        'mod reach {',ref[ref.index('const RUNTIME'):ref.index('pub(crate) fn enabled')],
        ref[ref.index('pub(crate) fn runtime'):],'}']
    for name in ('reach.js',):
        (work/name).write_bytes((src/name).read_bytes())
    inputs=(tree/'web/tests/support/reach.rs').read_text()
    margins=re.findall(r'\("([^"]+)", \d+\.\)',inputs)
    assert margins
    bodies.append('const EDGES: &[&str]=&'+repr(sorted(set(margins))).replace("'",'"')+';')
    bodies+=['mod routes {',function('routes','select_template'),'}']+window_bodies(src,work)
    path=work/'reference.rs'
    path.write_text('\n'.join(bodies)+symbol_body(tree))
    return path

def window_bodies(src,work):
    for f in src.glob('list-window*.js'):
        (work/f.name).write_bytes(f.read_bytes())
    s=(src/'list_window.rs').read_text()
    lazy=(src/'list_window_lazy.rs').read_text()
    fields=s[s.index('#[derive(Default, Clone, Copy)]'):s.index('impl Selection')]
    options='''impl Selection {
        pub fn unpack(mask:u32, margin:Option<EdgeMargin>) -> Self {
            let bit=|i:u32| mask&(1u32<<i)!=0;
            Self {
    '''
    flags='document element proven estimated measured_document measured_element pins unpinned reach measured_reach measured_end start end scroll fragments patch_items literal_items fragment_children edge_margin no_edge_margin lazy recycle no_recycle'.split()
    options+=''.join(f'{name}: bit({i}),\n' for i,name in enumerate(flags))
    options+='margin,page_items_indexed:bit(23).then_some(bit(24)),}}\n'
    options+='pub fn packed(&self)->[u64;4]{let (t,a,b)=crate::pack(self.margin);let mut x=0u64;'
    options+=''.join(f'x|=(self.{name} as u64)<<{i};' for i,name in enumerate(flags))
    options+='x|=(self.page_items_indexed.is_some() as u64)<<23;x|=(self.page_items_indexed.unwrap_or(false) as u64)<<24;[x,t as u64,a,b]}'
    options+="""
        pub fn add(&mut self,x:u32,margin:Option<EdgeMargin>){
            let f=|i:u32| x&(1u32<<i)!=0;
            let w=Window{pitch:1.,port:None,document:f(0),measured:f(3),pins:f(6),start:f(11),
                end:f(12),scroll:f(13),fragments:f(14),patch_items:f(15),fragment_children:f(17),
                edge_margin:f(18),margin,lazy:f(20),recycle:f(21),item_only_key:false,row_root:0};
            self.include(w);
            self.include_lazy(w)
        }
    """
    retry=next(l for l in (src/'route_scroll.rs').read_text().splitlines() if 'const RETRY_IDENTITY:' in l)
    limit=next(l for l in (src.parent.parent/'plan/src/strings.rs').read_text().splitlines() if 'const MAX_STRING:' in l)
    return ['mod route_scroll {',retry,'}','mod list_window { use super::reach::EdgeMargin;',
            s[s.index('#[derive(Clone, Copy)]'):s.index('impl Window')],
            s[s.index('pub(crate) fn route_restore'):s.index('pub(crate) fn containment')],
            fields,options,s[s.index('    pub(crate) fn merge_from'):s.index('#[cfg(test)]')],
            'mod lazy { use super::Selection; mod exact_plan {pub mod strings {',limit,'}}',
            lazy[lazy.index('pub(super) struct LazyParts'):lazy.index('pub(super) fn classify')],
            lazy[lazy.index('pub(super) fn parts'):lazy.index('#[cfg(test)]')],'}}']

def symbol_body(tree):
    source=(tree/'web/src/grouped.rs').read_text()
    return """
mod symbols {
    struct Plan(bool,bool);
    type NodesId=u32;
    #[allow(non_snake_case)]
    fn NodesId(id:u32)->NodesId{id}
    struct Node {parent:Option<u32>,arm:Option<u32>}
    impl Plan{fn node(&self,_:NodesId)->Node{Node{parent:Some(0),arm:None}}}
    fn parent(_: &Plan,p:Option<u32>,_:Option<u32>)->Option<u32>{p}
    fn marked(plan:&Plan,_:&Node)->bool{plan.0}
    enum StyleId{Width,Height,ObjectFit}
    fn says(plan:&Plan,_:&Node,_:&[StyleId])->bool{plan.1}
    pub fn mark(s:&str,row:bool,sized:bool)->i32{
        match symbol(&Plan(row,sized),1,s){None=>0,Some((_,"lead"))=>1,Some((_,"accessory"))=>2,_=>unreachable!()}
    }
"""+source[source.index('fn symbol('):source.index('pub(crate) fn symbol_mark')]+'}'
