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
    s=s.replace("    props: PropList,", "    props: Attributes,")
    span('    by_id: HashMap','    document_style:', '    graph: Graph,\n    cascade: Cascade,\n')
    s=s.replace("    display_scale: f32,", "    settings: k::KsTreeSettings,")
    s=s.replace("ios_starts: OnceLock<Vec<StyleProps>>", "ios_starts: TextCache")
    span('static HEADER_START:', 'impl StyleTree {')
    span('    /// Create an empty style tree', '    /// Alias for')
    span('    /// Environment populated with root', '    /// Update the environment')
    span('    /// Find all node ids', '\n}\n')
    s=s.replace('self.tree.nodes[s].id','self.tree.graph.record(s).id')
    s=s.replace("    env: Env,", "    env: Page,")
    method('env', 'self.env.read()')
    method('set_env', 'self.env=Page::install(env); self.resolve_relative();')
    method('children','self.tree.graph.children(self.idx).to_vec()')
    method('child_nodes', '''let tree=self.tree;
        let ids=tree.graph.children(self.idx);
        NodeCursor {tree,ids,range:k::KsChildCursor{tree:1,front:0,back:ids.len().try_into().unwrap()}}''')
    method('color_scheme_dark', '''let raw=self.computed_row(StyleId::ColorScheme,|s|s.color_scheme as u32);
        match k::ks_tree_scheme(raw).unwrap(){
            0=>None,1=>Some(false),3=>Some(true),_=>unreachable!()
        }''')
    method('starts','self.tree.resolve(self.idx,id,3,metrics::column()) >> 32 == 5')
    method('text_color','self.tree.cascade.ink(self.tree.resolve(self.idx,StyleId::TextColor,1,metrics::column()))')
    method('is_inline_run','''let parent=self.tree.parent_idx(self.idx).map_or(u32::MAX,|p|self.tree.graph.record(p).nodeType);
        k::ks_tree_inline(self.node_type as u32,parent).unwrap()''')
    method('computed_style','self.compose(rows)')
    p.write_text(s+'\n'+'\n'.join((here/(part+'.inc')).read_text() for part in ('graph','attributes','tree','cascade','starts','initial','queries','document','page')))
