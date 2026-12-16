"""Replace the topology owner and traversal in the disposable workspace."""
from pathlib import Path
here=Path(__file__).resolve().parent

def apply(dest):
    p=dest/'kernel/style/src/style_tree.rs'
    s=p.read_text().replace('use std::collections::HashMap;','')
    def span(a,b,replacement=''):
        nonlocal s
        i=s.index(a)
        s=s[:i]+replacement+s[s.index(b,i):]
    def method(name,body):
        nonlocal s
        i=s.index('{',s.index('fn '+name+'('))+1
        s=s[:i]+'\n        '+body+s[s.index('\n    }',i):]
    span('struct StyleNode {','    props: PropList,','#[derive(Default)]\nstruct StyleNode {\n')
    span('    by_id: HashMap','    document_style:', '    graph: Graph,\n')
    span('            by_id: HashMap','            document_style:', '            graph: Graph::default(),\n')
    span('    pub fn apply(', '    pub fn node_by_key(')
    span('    pub fn find_by_id(', '    pub fn find_first_by_test_id(')
    span('    pub fn select_chosen(', '    fn is_neutral_header(')
    span('    fn bare_text_style(', '    fn control_text_start(')
    span('    fn inherited_source(', '\n}\n')
    s=s.replace('let Some(&idx) = self.by_id.get(&view)', 'let Some(idx) = self.graph.slot(view)')
    s=s.replace('let Some(&cidx) = self.by_id.get(&child)','let Some(cidx) = self.graph.slot(child)')
    s=s.replace('for &child in &n.children','for &child in self.graph.children(idx)')
    s=s.replace('self.nodes[idx].children.iter()', 'self.graph.children(idx).iter()')
    s=s.replace('n.children.', 'self.graph.children(idx).')
    s=s.replace('self.by_id.get(child).is_some_and(|&cidx|', 'self.graph.slot(*child).is_some_and(|cidx|')
    s=s.replace('self.nodes[cidx].node_type','self.kind(cidx)').replace('cn.node_type','self.kind(cidx)').replace('n.node_type','self.kind(idx)')
    s=s.replace('self.tree.nodes[s].id','self.tree.graph.record(s).id')
    method('children','self.tree.graph.children(self.idx).to_vec()')
    method('child_nodes', '''let tree=self.tree;
        tree.graph.children(self.idx).iter().map(move |&id|{
            tree.node(id).unwrap_or_else(||panic!("{}",graph_error(13,id)))
        })''')
    method('starts','self.tree.read_source(self.idx,id,3).2')
    method('is_inline_run','''let parent=self.tree.parent_idx(self.idx).map_or(u32::MAX,|p|self.tree.graph.record(p).nodeType);
        k::ks_tree_inline(self.node_type as u32,parent).unwrap()''')
    method('computed_style','''let mut out=self.style.clone();
        let mut ids=[0;256];
        let n=k::ks_tree_copy(&rows.words,&StyleMask::INHERITED.words,&out.mask.words,&mut ids).unwrap();
        for &i in &ids[..n as usize]{
            let id=StyleId::from_bit(i as u32).unwrap();
            let src=self.tree.computed_source(self.idx,id);
            if src.mask.has(id){out.copy_rows(src,StyleMask::of(id))}
        }
        out''')
    p.write_text(s+'\n'+'\n'.join((here/(part+'.inc')).read_text() for part in ('graph','tree','cascade')))
