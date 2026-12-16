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
    sub('    modal_nodes: BTreeSet<u32>,','    state: Cell<k::AppleHeld>,\n    pub(super) visible: Vec<u32>,')
    sub('if !self.order_ready.get() {','if !k::apple_snapshot_cached(&self.state.get(),true).unwrap() {')
    sub('if !self.all_ready.get() {','if !k::apple_snapshot_cached(&self.state.get(),false).unwrap() {')
    sub('.update(&h.scene, r.header.whole', '.update(&h.shot, &h.roots, r.header.whole')
    sub('*order = self.scene.reading_order();','''let hidden: Vec<_> = self.visible.iter().map(|v|v&1).collect();
            *order = self.shot.order(&hidden);''')
    cut('            all.clear();','            self.all_ready.set(true);',
        '            *all = self.shot.order(&[]);\n')
    sub('self.order_ready.set(true);','self.ready(true,order.len());')
    sub('self.all_ready.set(true);','self.ready(false,all.len());')
    cut('            h.order_ready.set(false);','            true\n','            h.install(r,candidate.expect("accepted scene must stage in K"));\n')
    sub('    match h.scene.apply(r) {','    let candidate=h.shot.stage(r);\n    match h.scene.apply(r) {')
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
    sub('        emit(ctx, &out, text.as_ptr(), text.len());',"""        let mut pending=k::AppleRequest::default();
        assert!(k::apple_snapshot_visit_reorders(&mut pending,scene.header.session,scene.header.generation.into(),
            row.node.into(),&dst,text.as_bytes()).unwrap());
        emit(ctx,&out,text.as_ptr().add(pending.start as usize),pending.len as usize);
        let reply=k::AppleCompletion{operation:pending.operation,session:pending.session,generation:pending.generation,
            ticket:pending.ticket,..Default::default()};
        assert!(k::apple_snapshot_finish(&mut pending,&reply).unwrap());""")
    path.write_text(s+f'\n#[path="{work}/abi/shot.rs"] mod shot;\n'+include('projection')+include('adapter')+include('adapter/held'))
    path=tree/'apple/src/observation.rs'
    s=path.read_text()
    cut('    let offsets: Value', '    let nodes:Vec<_>',include('observe_inputs'))
    cut('    for i in &tables.items {','    let ax: Vec<_>',include('points'))
    cut('    if output.len() <= capacity', '\n}', """    let dst=if capacity==0 { &mut [][..] } else {
        slice::from_raw_parts_mut(out,capacity.min(output.len()))
    };
    held.publish(output.as_bytes(),dst)""")
    path.write_text(s)
    build=tree/'apple/build.rs'
    extra=f'    println!("cargo:rustc-link-search=native={work}");\n    println!("cargo:rustc-link-lib=static=shot");\n'
    base=build.read_text() if build.exists() else 'fn main() {\n}\n'
    build.write_text(base.rsplit('}',1)[0]+extra+'}\n')
