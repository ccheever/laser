"""Replace only production bodies in the disposable Rust workspace."""
from pathlib import Path

def install(root,tree,work):
    def include(name): return (root/'oracle'/(name+'.rs')).read_text()
    path=tree/'apple/src/snapshot.rs'
    s=path.read_text()
    def cut(a,b,body):
        nonlocal s
        start=s.index(a)
        end=s.index(b,start+len(a))
        s=s[:start]+body+s[end:]
    def body(name,replacement):
        nonlocal s
        start=s.index(' {',s.index('fn '+name+'('))+2
        end=s.index('\n}',start)
        s=s[:start]+'\n    '+replacement+s[end:]
    def sub(a,b):
        nonlocal s
        assert a in s, a
        s=s.replace(a,b)
    cut('fn uikit_presentation(', '#[cfg(exact_apple_canvas)]\nimpl Held', '')
    cut('    fn update_modals(', '    fn ensure_order(', '')
    sub('    grid: exact_scene::PixelGrid,','    grid: Pixels,\n    pub(super) shot: Forest,')
    sub('    modal_nodes: BTreeSet<u32>,','    pub(super) state: Cell<k::AppleHeld>,\n    pub(super) visible: Vec<u32>,')
    sub('.update(&h.scene, r.header.whole', '.update(&h.shot, r.header.whole')
    cut('    fn ensure_order(', '\n}', '''    fn ensure_order(&self) -> &[u32] { self.list(true,&self.order) }
    fn ensure_all(&self) -> &[u32] { self.list(false,&self.all) }''')
    cut('            h.roots.clear();','            true\n','            h.install(r,candidate.expect("accepted scene must stage in K"));\n')
    sub('    match h.scene.apply(r) {','    let candidate=h.shot.stage(r);\n    match h.scene.apply(r) {')
    sub('format!("{e}; request a whole snapshot with Engine::refuse")','message(true,0,Some(&e.to_string()))')
    body('exact_snapshot_apply_measured',"""if !exact_snapshot_apply(raw,revision) {return false;}
    let h=&*raw.cast::<Held>();
    h.ensure_order();
    h.ensure_all();
    let counts=k::apple_snapshot_measure(&h.shot.rows,&h.visible).unwrap();
    *work=(counts as u32) as usize;
    *work.add(1)=(counts>>32) as usize;
    true""")
    body('exact_snapshot_inert',"""let h=&*raw.cast::<Held>();
    k::apple_snapshot_inert(&h.shot.rows,&h.visible,node).unwrap()""")
    body('exact_snapshot_title',"""let h=&*raw.cast::<Held>();
    let titles:Vec<_>=h.scene.rows::<exact_scene::DocumentTitle>().values().map(|v|v.0.node).collect();
    let select=|order:&[u32]| k::apple_snapshot_title(&h.shot.rows,&titles,&h.visible,order).unwrap();
    let mut id=select(&[]);
    if id==-2 {id=select(h.ensure_all());}
    let title=u32::try_from(id).ok().and_then(|v|h.scene.row::<exact_scene::DocumentTitle>(v));
    *count=title.map_or(0,|v|v.1.len());
    title.map_or(ptr::null(),|v|v.1.as_ptr())""")
    body('exact_snapshot_parent','k::apple_snapshot_parent(&(*raw.cast::<Held>()).shot.rows,node).unwrap()')
    body('exact_snapshot_has_modal','k::apple_snapshot_has_modal(&(*raw.cast::<Held>()).state.get()).unwrap()')
    body('exact_snapshot_place','k::apple_snapshot_place((*raw.cast::<Held>()).ensure_all(),node).unwrap()')
    body('exact_snapshot_children','''let shot=&(*raw.cast::<Held>()).shot;
    let span=shot.index.borrow_mut().0.span(0,node).unwrap();
    let start=(span as u32) as usize;
    let children=&shot.links[start..start+(span>>32) as usize];
    *count=children.len();
    children.as_ptr()''')
    body('exact_snapshot_scroll_extent','''let h=&*raw.cast::<Held>();
    let (w,y)=h.scene.row::<exact_scene::ScrollExtent>(scroll)
        .map_or((0.,0.),|(e,_)| (e.width,e.height));
    let extent=k::apple_snapshot_extent(&h.shot.rows,&h.shot.geom,scroll,
        w.to_bits(),y.to_bits(),&mut vec![0;h.shot.ids.len()]).unwrap();
    *width=f32::from_bits(extent as u32);
    *height=f32::from_bits((extent>>32) as u32);''')
    sub('r.header.base = (*raw.cast::<Held>()).scene.header.revision;',
        'r.header.base=k::apple_snapshot_base((*raw.cast::<Held>()).scene.header.revision,r.header.base,1).unwrap();')
    sub('r.header.base += 1;', include('adapter/wrong'))
    body('exact_snapshot_node_table_mask','''let cat=&(*raw.cast::<Held>()).shot.catalogue;
    let mut tables=vec![0;cat.cols.len()/4];
    let count=k::apple_snapshot_tables(&cat.cols,&cat.keys,node,&mut tables).unwrap();
    let template=exact_scene::Table::named("RowTemplate").map_or(u32::MAX,|t|t as u32);
    k::apple_snapshot_mask(&tables[..usize::try_from(count).unwrap()],template).unwrap()''')
    cut('    for (row, text) in scene.rows::<exact_scene::Reorder>()', '\n}', include('adapter/visit'))
    path.write_text(s+f'\n#[path="{work}/abi/shot.rs"] mod shot;\n#[path="{work}/branchesabi/branches.rs"] mod branches;\n'+include('projection')+include('adapter')+include('adapter/held')+include('adapter/catalogue'))
    path=tree/'apple/src/observation.rs'
    s=path.read_text()
    cut('    let offsets: Value', '\n}',include('observe_inputs')+include('adapter/document'))
    path.write_text(s)
    build=tree/'apple/build.rs'
    extra=f'    println!("cargo:rustc-link-search=native={work}");\n    println!("cargo:rustc-link-lib=static=shot");\n    println!("cargo:rustc-link-lib=static=branches");\n'
    base=build.read_text() if build.exists() else 'fn main() {\n}\n'
    build.write_text(base.rsplit('}',1)[0]+extra+'}\n')
