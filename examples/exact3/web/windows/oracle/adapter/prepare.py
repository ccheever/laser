from pathlib import Path
import os,shutil,subprocess

def install(tree, work, rust):
    if not (tree/'Cargo.toml').exists():
        shutil.copytree(rust,tree,symlinks=True,dirs_exist_ok=True,ignore=shutil.ignore_patterns('.git','target'))
    (tree/"target").mkdir(exist_ok=True)
    adapter=Path(__file__).resolve().parent
    src=tree/'web/src'
    def read(name):return (rust/'web/src'/(name+'.rs')).read_text()
    lib=read('lib').replace('#![forbid(unsafe_code)]','#![forbid(unsafe_code)]\nextern crate windows_k;')
    shared=Path('../shared/adapter/plan_view.rs').resolve(strict=True)
    (src/'lib.rs').write_text(lib+f'\n#[path = "{shared}"] mod shared_plan_view;\n')
    build=(rust/'web/build.rs').read_text()
    (tree/'web/build.rs').write_text(build.replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}",env!("WINDOWS_LIB"));
    println!("cargo:rerun-if-changed={}/libwindows_k.rlib",env!("WINDOWS_LIB"));'''))
    shutil.copy(adapter/'reach.rs',src)
    s=read('list_window')
    s=(s[:s.index('impl Window')]+s[s.index('fn positive('):s.index('    let constant =')]
       +(adapter/'pitch.rs').read_text()
       +s[s.index('pub(crate) fn lazy_parent'):s.index('fn descendants(')]
       +(adapter/'index.rs').read_text()
       +(adapter/'cache.rs').read_text()
       +s[s.index('pub(crate) fn contains_region'):s.index('fn contains(')]
       +s[s.index('pub(crate) fn enabled'):s.index('fn has_enclosing_repeat')]
       +s[s.index('#[derive(Default, Clone, Copy)]'):s.index('impl Selection')]
       +(adapter/'selection.rs').read_text()
       +s[s.index('#[allow('):s.index('    let counter = |body|')]+(adapter/'window.rs').read_text()
       +s[s.index('#[cfg(test)]'):])
    s=s.replace('fn admit(plan: &Plan, id:', 'fn admit(index:&WindowIndex, table:&WindowRows, plan: &Plan, id:')
    s=s.replace('node: &NodesRow) -> Option<Window> {\n    use StyleId::*;', 'node: &NodesRow) -> Option<(u32,[u64;6],u32,u64,u64)> {\n    use StyleId::*;')
    field='OnceCell<BTreeMap<usize, crate::list_window::Window>>'
    assert read('plan').count(field)==1
    (src/'plan.rs').write_text(read('plan').replace(field,'OnceCell<crate::list_window::WindowRows>'))
    (src/'list_window.rs').write_text(s)
    s=read('list_window_lazy')
    s=s[:s.index('pub(super) struct LazyParts')]+(adapter/'pages.rs').read_text()+(adapter/'lazy.rs').read_text()+s[s.index('#[cfg(test)]'):]
    (src/'list_window_lazy.rs').write_text(s)
    s=read('grouped')
    s=(s[:s.index('const LOOK_PAST')]+s[s.index('pub(crate) fn neutral'):s.index('// Walk backwards')]
       +(adapter/'neutral.rs').read_text()+s[s.index('fn is_prop'):s.index('fn length_metric')]+s[s.index('fn symbol('):])
    s=s[:s.index('    let mut resolved =')]+(adapter/'bodies.rs').read_text()+s[s.index('fn specialize('):]
    s=s[:s.index('fn css_length(')]+s[s.index('fn symbol('):]
    s=(s[:s.index('fn symbol(')]+s[s.index('pub(crate) fn symbol_mark'):s.index('pub(crate) fn row(')]
       +s[s.index('pub(crate) fn document_sheet'):s.index('fn stylesheet(')]
       +s[s.index('fn marked('):s.index('/// A bit per possible')]+(adapter/'grouped.rs').read_text())
    s=s[:s.index('fn leading_rows(')]+s[s.index('fn fixed_length('):]
    s=s[:s.index('fn marked(')]+(adapter/'card_view.rs').read_text()+s[s.index('#[derive(Default)]\npub(crate) struct PointerChecks'):]
    s=s.replace('symbol(plan, site, source)','symbol(plan, &Cards::new(plan), site, source)')
    s=s.replace('let cards = cards(plan);','let cards = Cards::new(plan);')
    s=s.replace('filter(|(_, node)| marked(plan, node)', 'filter(|(i, node)| cards.sites[*i].marked!=0')
    s=s.replace('for site in leading_rows(plan)', 'for site in leading_rows(plan,&cards)')
    s=s.replace('for card in cards {','for card in cards.ids() {')
    s=s.replace('runs(plan, Some(card), None, 0)','runs(plan, &cards, card)')
    s=s[:s.index('#[derive(Default)]\npub(crate) struct PointerChecks')]+(adapter/'pointer.rs').read_text()+s[s.index('fn visibility('):]
    s=s[:s.index('    let mut media = BTreeMap::new();')]+(adapter/'media.rs').read_text()+s[s.index('        refuse(census, map, app, site,'):]
    s=(s[:s.index('        if node.node_type == NodeType::Image')]+"""
        let flags=crate::windows_k::flags(&[true,false,node.node_type==NodeType::Image as u8,
            cards.source(plan,site).is_some_and(|s|s.starts_with("symbol:")),
            padding_bottom(plan,&node).is_some()]);
        let reason=crate::windows_k::web_grouped_admit(flags,false).unwrap();
        if reason==2 {
""" +s[s.index('            refuse(',s.index('        if node.node_type == NodeType::Image')):])
    s=s.replace('else if padding_bottom(plan, &node).is_none()', 'else if reason==3')
    start=s.index('        if !bottom(plan, &node)',s.index('    for site in leading_rows(plan,&cards)'))
    s=s[:start]+"""
        let flags=crate::windows_k::flags(&[false,bottom(plan,&node),false,false,false,true,
            says(plan,&node,&[StyleId::ColumnGap]),census.pointer.style(site.0,StyleId::ColumnGap),
            fixed_length(plan,&node,StyleId::ColumnGap).is_some()]);
        if crate::windows_k::web_grouped_admit(flags,true).unwrap()==4 {
"""+s[s.index('            refuse(',start):]
    (src/'grouped.rs').write_text(s)
    s=read('height_drag')
    s=(s[:s.index('pub(crate) fn releases')]+s[s.index('pub(crate) fn admit'):s.index('fn shape(')]
       +s[s.index('fn literal'):s.index('fn ancestors')]+s[s.index('fn parent'):s.index('fn spring_segments')]
       +(adapter/'height.rs').read_text())
    s=(s[:s.index('            write!(')]+(adapter/'style.rs').read_text()
       +s[s.index('fn held_transition'):s.index('    if !css.is_empty()')]+"""
    let row=crate::windows_k::bytes("transition",|dst|crate::windows_k::web_transition_css(
        property.as_bytes(),duration.to_bits(),easing.as_bytes(),row.delay.to_bits(),!css.is_empty(),dst).unwrap());
    css.push_str(&row);
    Ok(())
}
"""+s[s.index('fn css_property'):])
    s=(s[:s.index("fn validate(")]+(adapter/'transition.rs').read_text()
       +s[s.index("pub(crate) fn selected"):s.index("fn css_property(")]+s[s.index("const MAX_SEGMENTS"):])
    s=s.replace("Transitions::parse(&word)", "parse_transition(&word)")
    s=s.replace('handles: BTreeMap<u32, u32>', 'table: Vec<u32>')
    s=(s[:s.index('        .and_then(|drags|')]+"""
        .and_then(|drags| selection(drags, snapshot))
"""+s[s.index('        .map_err(|(site, message)|'):])
    s=(s[:s.index('fn literal')]+(adapter/'drag_table.rs').read_text()
        +s[s.index('fn transition_choices'):s.index('pub(crate) fn selected')]
        +s[s.index('impl HeightDrags'):])
    s=s.replace('targets: BTreeMap<u32, Vec<Transitions>>,',"""targets: Vec<crate::windows_k::WebWindowsTarget>,
        data: Vec<f64>, spans: Vec<crate::windows_k::WebWindowsWord>,""")
    s=s[:s.index('    fn dynamic_choices(')]+s[s.index('    pub(crate) fn choice_declaration'):]
    s=s.replace('self.dynamic_choices().position(|t| t == transition)','self.find_choice(transition)')
    s=s.replace('let mut words = std::collections::BTreeSet::new();','let mut words = Words::default();')
    s=s.replace('words.insert(word.to_owned());','words.push(word);')
    s=s.replace('    for word in words {',"""    let mut seen=HeightDrags::default();
    for index in words.ordered().0 {
        let span=words.spans[index as usize];
        let word=std::str::from_utf8(&words.text[span.start as usize..][..span.size as usize]).unwrap();""")
    s=s.replace('if !choices.contains(&transition) {',"""if crate::windows_k::web_height_match(&seen.data,&seen.spans,&encode_transitions(&transition)).unwrap()==0 {
            seen.append(&transition);""")
    s+=(adapter/'choices.rs').read_text()
    (src/'height_drag.rs').write_text(s)
    library(work)

def library(work):
    adapter=Path(__file__).resolve().parent
    os.environ.update(WINDOWS_LIB=str(work),BINDINGS=str(work/'windows.rs'))
    subprocess.run(['rustc','--edition=2021','--crate-type=rlib','--crate-name','windows_k','-O',
        '-L','native='+str(work),'-lstatic=windows',adapter/'lib.rs','-o',work/'libwindows_k.rlib'],check=True)

if __name__=='__main__':
    work=Path(os.environ['TMPDIR'])
    install(work/'linked',work,Path(os.environ['RUST_TREE']))
