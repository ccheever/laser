// Only in the scratch workspace. K writes the retained structure and geometry.
// Typed scene values remain available to the host through exact_scene.
pub(super) use shot::ffi as k;
pub(super) struct Forest {
    pub(super) rows: Vec<u32>,
    pub(super) geom: Vec<u32>,
    children: Vec<Vec<u32>>,
}
impl Default for Forest {
    fn default() -> Self {
        Self { rows: vec![0;8], geom: vec![], children: vec![] }
    }
}
impl Forest {
    fn stage(&self,r:&Revision) -> Result<Self,u32> {
        let (wire,rects,mut roles,removed)=columns(r);
        for row in roles.chunks_exact_mut(2) {
            row[1]=k::apple_snapshot_ordinal(row[1],exact_scene::Kind::Canvas as u32).unwrap();
        }
        let cap=self.rows[5] as usize+r.nodes.len();
        let mut rows=vec![0;8+8*cap];
        let mut geom=vec![0;5*cap];
        let status=k::apple_snapshot_apply(&wire,exact_scene::SCHEMA as u32,&rects,&roles,&removed,
            &self.rows,&self.geom,&mut rows,&mut geom).unwrap();
        if status!=0 { return Err(status); }
        let count=rows[5] as usize;
        rows.truncate(8+count*8);
        geom.truncate(5*count);
        let mut scratch=vec![0;count];
        let children=rows[8..].chunks_exact(8).map(|row| {
            let n=k::apple_snapshot_children(&rows,row[0],&mut scratch).unwrap();
            scratch[..n as usize].to_vec()
        }).collect();
        Ok(Self{rows,geom,children})
    }
    fn order(&self, hidden:&[u32]) -> Vec<u32> {
        let mut out=vec![0;self.children.len()];
        let count=k::apple_snapshot_walk(&self.rows,hidden,&mut out).unwrap();
        assert!(count as usize<=out.len());
        out.truncate(count as usize);
        out
    }
}
struct Pixels {
    keys:Vec<u32>,
    grid:Vec<f64>,
    changed:Vec<u32>,
}
impl Default for Pixels {
    fn default()->Self { Self{keys:vec![0],grid:vec![0.;3],changed:vec![]} }
}
impl Pixels {
    fn update(&mut self, shot:&Forest, roots:&[u32], whole:bool, scale:f64,
              dirty:&[u32], removed:impl Iterator<Item=u32>) -> &[u32] {
        let ids:Vec<_>=shot.rows[8..].chunks_exact(8).map(|row| row[0]).collect();
        let coords:Vec<_>=shot.geom.chunks_exact(5).flat_map(|r|
            [f32::from_bits(r[0]) as f64,f32::from_bits(r[1]) as f64]).collect();
        let mut forest=vec![roots.len() as u32];
        forest.extend_from_slice(roots);
        for list in &shot.children {
            forest.push(list.len() as u32);
            forest.extend_from_slice(list);
        }
        let removed:Vec<_>=removed.collect();
        let n=(ids.len()+1).max(self.keys.len());
        self.keys.resize(n,0);
        self.grid.resize(3*n,0.);
        self.changed.resize(n,0);
        let count=k::scene_sparse_update(&mut self.keys,&mut self.grid,&ids,&forest,&coords,whole,
            scale,dirty,&removed,&mut vec![0;3*n],&mut vec![0.;2*n],&mut vec![0;dirty.len()],
            &mut vec![0;n.max(dirty.len())],&mut self.changed).unwrap();
        &self.changed[..count as usize]
    }
    fn frame(&self,parent:Option<u32>,rect:[f64;4]) -> [f64;4] {
        let mut out=[0.;4];
        assert!(k::scene_sparse_frame(&self.keys,&self.grid,parent.is_some(),
            parent.unwrap_or_default(),&rect,&mut out).unwrap());
        out
    }
}
impl Held {
    pub(super) fn probes(&self, node:u32, offsets:&[u32], clip:&[u32]) -> Vec<u32> {
        let mut xy=vec![0;82];
        let len=k::apple_snapshot_observe(&self.shot.rows,&self.shot.geom,offsets,node,clip,&mut xy).unwrap();
        xy.truncate(len as usize);
        xy
    }
}
fn uikit_presentation(r:&Revision) -> Result<(), String> {
    let desktop=cfg!(exact_host_appkit);
    let (_,rects,roles,_)=columns(r);
    let result=k::apple_snapshot_presentation(&rects,&roles,desktop,
        cfg!(any(exact_apple_canvas,exact_apple_world)),exact_scene::Kind::Canvas as u32,
        cfg!(exact_native),cfg!(exact_scene_admission)).unwrap();
    if result==0 { return Ok(()); }
    let i=(result as u32-1) as usize;
    let (node,name)=if result>>32==0 {
        let n=&r.nodes[i];
        (n.node,exact_scene::Kind::of(n.kind).map(exact_scene::Kind::name))
    } else {
        let a=&r.roles[i];
        (a.node,Role::of(a.role).map(Role::name))
    };
    let host=if desktop { "appkit" } else { "uikit" };
    let name=name.unwrap_or("a value outside the scene's table");
    Err(format!("{host} does not present {name} (node {node}); see scene/tables/scene.json"))
}

impl Held {
    pub(super) fn publish(&self, document:&[u8], dst:&mut [u8]) -> usize {
        k::apple_snapshot_publish(document,dst).unwrap() as usize
    }
}
