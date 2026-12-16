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
    sub('    grid: exact_scene::PixelGrid,','    grid: Pixels,\n    shot: Forest,')
    sub('    modal_nodes: BTreeSet<u32>,','')
    sub('.update(&h.scene, r.header.whole', '.update(&h.shot, &h.roots, r.header.whole')
    sub('    order_ready: Cell<bool>,','    published: Cell<shot::ffi::AppleHeld>,\n    #[cfg(test)] order_ready: Cell<bool>,')
    sub('    all_ready: Cell<bool>,','    #[cfg(test)] all_ready: Cell<bool>,')
    cut('    fn ensure_order(', '\n}\n/// # Safety', """    pub(super) fn ensure_order(&self) -> &[u32] { self.cached_order(true) }
    fn ensure_all(&self) -> &[u32] { self.cached_order(false) }""")
    cut('            h.roots.clear();', '            true\n',
        '            h.publish(r, candidate.expect("accepted scene must stage in K"));\n')
    cut('    h.roots.clear();', '\n    true\n}', """    h.publish(r, candidate.expect("accepted scene must stage in K"));
    *h.order.get_mut() = h.scene.reading_order_visiting(|| *work += 1);
    let n = h.order.get_mut().len();
    h.release_to_cache(true, n);
    *work.add(1) += h.ensure_all().len();""")
    sub('*count = h.entries.len();', '*count = h.published.get().entries as usize;')
    for old in ('    match h.scene.apply(r) {','    if let Err(error) = h.scene.apply(r) {'):
        sub(old,'    let candidate=h.shot.stage(r);\n'+old)
    body('exact_snapshot_parent','k::apple_snapshot_parent(&(*raw.cast::<Held>()).shot.rows,node).unwrap()')
    body('exact_snapshot_has_modal','k::apple_snapshot_modal(&(*raw.cast::<Held>()).shot.geom).unwrap()')
    body('exact_snapshot_place','k::apple_snapshot_place((*raw.cast::<Held>()).ensure_all(),node).unwrap()')
    body('exact_snapshot_children','''let shot=&(*raw.cast::<Held>()).shot;
    let index=k::apple_snapshot_index(&shot.rows,node).unwrap() as usize;
    let children=shot.children.get(index).map_or(&[][..],|v| v.as_slice());
    *count=children.len();
    children.as_ptr()''')
    body('exact_snapshot_scroll_extent','''let h=&*raw.cast::<Held>();
    let (w,y)=h.scene.row::<exact_scene::ScrollExtent>(scroll)
        .map_or((0.,0.),|(e,_)| (e.width,e.height));
    let extent=k::apple_snapshot_extent(&h.shot.rows,&h.shot.geom,scroll,
        w.to_bits(),y.to_bits(),&mut vec![0;h.shot.children.len()]).unwrap();
    *width=f32::from_bits(extent as u32);
    *height=f32::from_bits((extent>>32) as u32);''')
    sub('r.header.base = (*raw.cast::<Held>()).scene.header.revision;',
        'r.header.base=k::apple_snapshot_base((*raw.cast::<Held>()).scene.header.revision,r.header.base,1).unwrap();')
    sub('r.header.base += 1;', 'r.header.base=k::apple_snapshot_base(0,r.header.base,2).unwrap();')
    sub('mask: u64,','tables: Vec<u32>,')
    cut('            // \x60RowTemplate\x60','            if R::BY_NODE','')
    sub('self.mask |= exact_scene::Header::table_bit(bit);','self.tables.push(bit);')
    sub('        mask: 0,','        tables: vec![],')
    sub('    m.mask\n','    k::apple_snapshot_mask(&m.tables,m.row_template.map_or(u32::MAX,|t| t as u32)).unwrap()\n')
    cut('        let (row_y, row_height) = if row.role == 1 {','        let out = ExactReorderRow', '''        let shot=&(*raw.cast::<Held>()).shot;
        let input=[row.node,row.role,row.parent_list,row.row_node,row.flags,row.index,row.id_len,row.first_y.to_bits(),0];
        let mut dst=[0;9];
        assert!(k::apple_snapshot_visit(&shot.rows,&shot.geom,&input,false,&mut dst).unwrap());
        let (row_y,row_height)=(f32::from_bits(dst[7]),f32::from_bits(dst[8]));
''')
    for i,name in enumerate('node role parent_list row_node flags index id_len'.split()):
        sub(f'            {name}: row.{name},',f'            {name}: dst[{i}],')
    path.write_text(s+f'\n#[path="{work}/abi/shot.rs"] mod shot;\n'+include('projection')+include('adapter')+include('cache'))
    path=tree/'apple/src/observation.rs'
    s=path.read_text()
    cut('    for i in &tables.items {','    let ax: Vec<_>',include('observe'))
    cut('    let ax: Vec<_> = scene', '        .map(|id| json!',
        '    let ax: Vec<_> = held.accessible().into_iter()\n')
    cut('    if output.len() <= capacity {', '    output.len()\n}', """    let count=snapshot::Held::copy_bytes(output.len(),capacity);
    if count!=0 {
        ptr::copy_nonoverlapping(output.as_ptr(), out, count);
    }
""")
    path.write_text(s)
    build=tree/'apple/build.rs'
    extra=f'    println!("cargo:rustc-link-search=native={work}");\n    println!("cargo:rustc-link-lib=static=shot");\n'
    base=build.read_text() if build.exists() else 'fn main() {\n}\n'
    build.write_text(base.rsplit('}',1)[0]+extra+'}\n')
