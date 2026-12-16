"""Retain only the Rust container, handle, fault, and GPU command boundaries described in coverage."""
from pathlib import Path
import shutil

def splice(s,start,end,repl):
    i=s.index(start)
    return s[:i]+repl+s[s.index(end,i):]

def geometry(s, published=False):
    s=splice(s,'    match format {','/// The views whose','''    k::rc_attribute(format as u32).unwrap()
}

''')
    adapter=Path(__file__).parent/'adapter'
    reaches=(adapter/'reaches.rs').read_text()
    if published or 'ranges.lsrk' in (adapter.parents[1]/'sources.order').read_text().split():
        reaches=reaches.replace('    tree: k::GDTree,','''    tree: k::GDTree,
    table: k::RcReachTable,
    inline: [k::RcReach;4],''').replace('            nodes: Vec::new(),','''            nodes: Vec::new(),
            table: Default::default(),
            inline: Default::default(),''')
        reaches=reaches.replace('            self.tree = k::rc_index_new().unwrap();','''            assert!(k::rc_assets_fill(&mut self.table,&mut self.inline,&mut self.tree,
                &mut self.nodes,&Default::default(),Default::default(),0,0,0,true).unwrap());''')
        reaches=reaches[:reaches.index('        let key = k::gd_pack')]+(adapter/'ranges.rs').read_text()
    s=splice(s,'/// The views whose','/// Which views',reaches)
    s=s.replace('Option<&[(u32, u32)]>', 'Option<&[u64]>')
    s=splice(s,'/// [`GeometryViews`]', '/// Wakes the views', (adapter/'views.rs').read_text())
    track=(adapter/'track.rs').read_text()
    if 'catalog.lsrk' in (adapter.parents[1]/'sources.order').read_text().split():
        track=track.replace('        for seat in', (adapter/'catalog.rs').read_text()+'        for seat in')
        track=splice(track,'                4 => {','                _ =>','                4 => drawn.extend_from_slice(&all),\n')
    s=splice(s,'        if self.tracks_view_geometry()', '        self.world_views = Some(Box::new(views));',track)
    s=s.replace('shared.insert(ScopeKey(None));','WorldViews::default().wake(producer, geometry, shared);')
    s=s.replace('if self.world_views.is_none() {','if self.world_views.is_none() && k::rc_assets_tracking(0,false,false,false).unwrap()==1 {')
    s=s.replace('use exact_game_core::data::{KeyMap, KeySet};','use exact_game_core::data::KeySet;')
    s=splice(s,'        if stride == 0','        Geometry {','''        let count=k::rc_vertex_count(stride as u64,vertices.len() as u64).unwrap();
        if count==0 {crate::refusal::geometry_vertices(producer,vertices.len(),stride);}
        let count=u32::try_from(count).expect("geometry vertex backing exceeds the mirror limit");
        let elements=indices.as_ref().map_or(count,|v|u32::try_from(v.len()).expect("geometry index count exceeds u32"));
        let indices=indices.map(|values|{
            let plan=k::rc_index_plan(&values,count,2,0,elements).unwrap();
            let width=match plan as u32{
                0=>crate::refusal::geometry_empty_indices(producer),
                1=>crate::refusal::geometry_index(producer,(plan>>32) as u32,count),
                w@(2|4)=>w,
                _=>unreachable!(),
            };
            let size=k::rc_index_size(elements,width).unwrap();
            let mut bytes=vec![0;u32::try_from(size).expect("index backing exceeds the mirror limit") as usize];
            assert!(k::rc_geometry_write(&[],&values,width,0,&mut bytes).unwrap());
            Mirror::of(width as usize,bytes)
        });
''')
    s=s.replace('RefCell<KeyMap<(u32, u32), (u32, u32)>>','RefCell<Reaches>')
    s=s.replace('reaches: RefCell::new(KeyMap::new())','reaches: RefCell::new(Reaches::default())')
    s=splice(s,'    pub fn remember(', '    pub fn write_indices(', (Path(__file__).parent/'adapter/cache.rs').read_text())
    return s[:s.index('        let Some(m) = &mut self.indices')]+'''        let width=self.indices.as_ref().map_or(0,|i|u32::try_from(i.stride()).unwrap());
        let Ok(n)=u32::try_from(values.len()) else {
            if width==0 {crate::refusal::geometry_empty_indices("asset");}
            crate::refusal::vertices_range("asset indices",values.len()*4,first,self.elements);
        };
        let plan=k::rc_index_plan(values,self.vertices.len(),width,first,self.elements).unwrap();
        let next=match plan as u32{
            5=>crate::refusal::geometry_empty_indices("asset"),
            3=>crate::refusal::vertices_range("asset indices",values.len()*4,first,self.elements),
            1=>crate::refusal::geometry_index("asset",(plan>>32) as u32,self.vertices.len()),
            0=>return 0,
            w@(2|4)=>w,
            _=>unreachable!(),
        };
        let m=self.indices.as_mut().unwrap();
        if width!=next{
            let size=k::rc_index_size(self.elements,next).unwrap();
            let bytes_needed=u32::try_from(size).expect("promoted index backing exceeds the mirror limit");
            let mut bytes=vec![0;bytes_needed as usize];
            self.reaches.get_mut().clear(next);
            assert!(k::rc_geometry_write(m.bytes(0,self.elements),values,next,first,&mut bytes).unwrap());
            *m=Mirror::of(next as usize,bytes);
            m.mark_all();
            return size;
        }
        let span=k::rc_index_dirty(first,n,width).unwrap();
        assert_ne!(span,u64::MAX,"dirty extent exceeds u32");
        self.reaches.get_mut().clear(next);
        let start=(span>>32) as u32;
        m.write_run(start,span as u32-start,|out|{
            assert!(k::rc_geometry_write(&[],values,width,first-start,out).unwrap());
        })
    }
}
use crate::rc_native as k;
'''

def layers(s):
    adapter=Path(__file__).parent/'adapter'
    s=splice(s,'#[derive(Clone, Copy)]','/// The bytes a frame', '''pub(crate) use crate::rc_native::RcLayerWrite as LayerWrite;
use crate::rc_native as k;

''')
    if 'dispatch.lsrk' in (adapter.parents[1]/'sources.order').read_text().split():
        s=splice(s,'        let found = self.slots.iter()', '        let refuse = || crate::refusal::layer_write', (adapter/'route.rs').read_text())
    s=s.replace('b.name == a.name','same_name(b.name,a.name)')
    s=s.replace('a.name == name','same_name(a.name,name)')
    s=splice(s,'    if MIPS || gpu.layer_write.is_none()', '    for array in', '''    match k::rc_assets_hooks(gpu.layer_write.is_some(), MIPS).unwrap() {
        0 => (),
        1 => gpu.layer_write = Some(write_layers::<false>),
        2 => gpu.layer_write = Some(write_layers::<true>),
        _ => unreachable!(),
    }
''')
    s=splice(s,'            let (bw, _) =','/// Writes rows of', (adapter/'rebuild.rs').read_text())
    s=splice(s,'    let mut wrote = false;', '    if gpu.fault(RenderFault::LayerQueueShrinks)', (adapter/'frame.rs').read_text())
    s=s.replace('renderer.epoch += u64::from(wrote);','publish_epoch(&mut renderer.epoch, finish.epoch);')
    s+=(adapter/'transfer.rs').read_text()
    s=s.replace('pixels.len() != (a.length)(a)','pixels.len() != a.mip(a.levels).1')
    s=s.replace('a.format.row_bytes(w.rect[2]) > u64::from(bytes)','!k::rc_layer_bound(a.format as u32,w.width,bytes).unwrap()')
    s=s.replace('let [x, y, width, height] = w.rect;', 'let LayerWrite{x,y,width,height,..}=*w;')
    s=splice(s,'            .map(|a| a.format.bytes_per_block())','        if bytes < min_bound', '''            .fold(4, |n, a| k::rc_assets_minimum(n, a.format as u32).unwrap());
''')
    s=splice(s,'        let inside = |at:', '        let pixels = s.producer.layer','''        let head=k::RcLayerWrite{slot:u32::try_from(slot).unwrap(),array:u32::try_from(array).unwrap(),layer,mip,x,y,width,height,row:0};
        if !k::rc_layer_accept(&head,a.format as u32,size[0],size[1],a.layers,a.levels,self.gpu.bound,rgba.len() as u64).unwrap(){refuse();}
        let binding=a.binding;
''')
    s=splice(s,'        for (row, from) in rgba.chunks_exact','        #[cfg(debug_assertions)]', '''        transfer(&head,a.format,size[0],mip_offset,a.format.block_rows(height),false,false,rgba,pixels);
        let slot=head.slot;
''')
    s=s.replace('self.gpu.writes.push(write);\n        self.epoch += 1;', '''let queue = &mut self.gpu.writes;
        let used = queue.len().try_into().unwrap();
        queue.push(LayerWrite::default());
        let stored = k::rc_assets_store(queue,used,&head,self.epoch).unwrap();
        assert_eq!(stored.count as usize,queue.len());
        publish_epoch(&mut self.epoch, stored.epoch);''')
    return s.replace('self.gpu.external || !self.gpu.writes.is_empty()', 'k::rc_assets_pending(self.gpu.external,self.gpu.writes.len().try_into().unwrap()).unwrap()')

def install(src):
    shutil.copyfile(Path(__file__).with_name('samplers.rs'),src/'registrar_samplers.rs')
    for name,adapt in [('records/geometry.rs',geometry),('layers.rs',layers)]:
        p=src/name
        p.write_text(adapt(p.read_text()))
