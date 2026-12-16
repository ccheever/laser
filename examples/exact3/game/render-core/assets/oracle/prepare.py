"""Retain only the Rust container, handle, fault, and GPU command boundaries described in coverage."""
from pathlib import Path
import shutil

def splice(s,start,end,repl):
    i=s.index(start)
    return s[:i]+repl+s[s.index(end,i):]

def geometry(s):
    s=splice(s,'    match format {','/// The views whose','''    k::rc_attribute(format as u32).unwrap()
}

''')
    adapter=Path(__file__).parent/'adapter'
    index=(adapter.parents[2]/'storage/oracle/adapter/index.rs').read_text()
    s=splice(s,'/// The views whose','/// Which views',index)
    s=s.replace('Option<&[(u32, u32)]>', 'Option<&[u64]>')
    s=splice(s,'/// [`GeometryViews`]', '/// Wakes the views', (adapter/'views.rs').read_text())
    s=splice(s,'        if self.tracks_view_geometry()', '        self.world_views = Some(Box::new(views));', (adapter/'track.rs').read_text())
    s=s.replace('shared.insert(ScopeKey(None));','WorldUsers::default().wake(false, shared);')
    s=s.replace('if self.world_views.is_none() {','if self.world_views.is_none() && k::rc_assets_tracking(0,false,false,false).unwrap()==1 {')
    s=s.replace('use exact_game_core::data::{KeyMap, KeySet};','use exact_game_core::data::KeySet;')
    s=splice(s,'        if stride == 0','        Geometry {','''        let count=k::rc_vertex_count(stride as u64,vertices.len() as u64).unwrap();
        if count==0 {crate::refusal::geometry_vertices(producer,vertices.len(),stride);}
        let count=count as u32;
        let elements=indices.as_ref().map_or(count,|v|v.len() as u32);
        let indices=indices.map(|values|{
            let plan=k::rc_index_plan(&values,count,2,0,elements).unwrap();
            let width=match plan as u32{
                0=>crate::refusal::geometry_empty_indices(producer),
                1=>crate::refusal::geometry_index(producer,(plan>>32) as u32,count),
                w@(2|4)=>w,
                _=>unreachable!(),
            };
            let mut bytes=vec![0;k::rc_index_size(elements,width).unwrap() as usize];
            assert!(k::rc_geometry_write(&[],&values,width,0,&mut bytes).unwrap());
            Mirror::of(width as usize,bytes)
        });
''')
    s=s.replace('RefCell<KeyMap<(u32, u32), (u32, u32)>>','RefCell<Vec<k::RcAssetsReach>>')
    s=s.replace('reaches: RefCell::new(KeyMap::new())','reaches: RefCell::new(Vec::new())')
    s=splice(s,'    pub fn remember(', '    pub fn write_indices(', (Path(__file__).parent/'adapter/cache.rs').read_text())
    return s[:s.index('        let Some(m) = &mut self.indices')]+'''        let width=self.indices.as_ref().map_or(0,|i|i.stride() as u32);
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
        let rows=self.reaches.get_mut();
        rows.truncate(k::rc_assets_invalidate(rows.len().try_into().unwrap(),next).unwrap() as usize);
        if width!=next{
            let size=k::rc_index_size(self.elements,next).unwrap();
            let mut bytes=vec![0;size as usize];
            assert!(k::rc_geometry_write(m.bytes(0,self.elements),values,next,first,&mut bytes).unwrap());
            *m=Mirror::of(next as usize,bytes);
            m.mark_all();
            return size;
        }
        let span=k::rc_index_dirty(first,values.len() as u32,width).unwrap();
        let start=(span>>32) as u32;
        m.write_run(start,span as u32-start,|out|{
            assert!(k::rc_geometry_write(&[],values,width,first-start,out).unwrap());
        })
    }
}
use crate::rc_native as k;
'''

def layers(s):
    s=splice(s,'            let (bw, _) =','            for mip in','''            let widest=k::rc_layer_widest(a.format as u32,gpu.bound,whole).unwrap();
''')
    s=splice(s,'        let (bw, bh) = array.format','        if rows == 0','''        let mut plan=[0;8];
        let head=write.raw();
        assert!(k::rc_layer_plan(&head,array.format as u32,room,whole,&mut plan).unwrap());
        let [rows,pitch,length,top,high,remaining,next,finished]=plan;
''')
    s=splice(s,'        let stride_bytes =','        let bytes = ByteRange','''        let pixels=slot.producer.layer(array.binding,write.layer);
        let offset=u32::try_from(w.bytes.len()).expect("a frame's bytes fit 4 GiB");
        let start=w.bytes.len();
        w.bytes.resize(start+length as usize,0);
        assert!(k::rc_layers_write(&head,array.format as u32,size[0],mip_offset as u64,rows,true,first,pixels,&mut w.bytes[start..]).unwrap());
        let region=Rect{x,y:top,width,height:high};
''')
    s=s.replace('room.saturating_sub(length)','remaining').replace('gpu.writes[done].row += rows;', 'gpu.writes[done].row=next;').replace('usize::from(write.row + rows == total_blk_rows)','finished as usize')
    s=s.replace('a.format.row_bytes(w.rect[2]) > u64::from(bytes)','!k::rc_layer_bound(a.format as u32,w.rect[2],bytes).unwrap()')
    s=splice(s,'        let inside = |at:', '        let pixels = s.producer.layer','''        let head=k::RcLayerWrite{slot:slot as u32,array:array as u32,layer,mip,x,y,width,height,row:0};
        if !k::rc_layer_accept(&head,a.format as u32,size[0],size[1],a.layers,a.levels,self.gpu.bound,rgba.len() as u64).unwrap(){refuse();}
        let binding=a.binding;
''')
    s=splice(s,'        for (row, from) in rgba.chunks_exact','        let (slot, array) = (slot as u32','''        assert!(k::rc_layers_write(&head,a.format as u32,size[0],mip_offset as u64,a.format.block_rows(height),false,false,rgba,pixels).unwrap());
''')
    return s+'''
use crate::rc_native as k;
impl LayerWrite{
    fn raw(self)->k::RcLayerWrite{
        let Self{slot,array,layer,mip,rect:[x,y,width,height],row}=self;
        k::RcLayerWrite{slot,array,layer,mip,x,y,width,height,row}
    }
}
'''

def install(src):
    shutil.copyfile(Path(__file__).with_name('samplers.rs'),src/'registrar_samplers.rs')
    for name,adapt in [('records/geometry.rs',geometry),('layers.rs',layers)]:
        p=src/name
        p.write_text(adapt(p.read_text()))
