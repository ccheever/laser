// Only in the scratch workspace. K writes the retained structure and geometry.
// Typed scene values remain available to the host through exact_scene.
pub(super) use shot::ffi as k;
pub(super) struct Forest {
    pub(super) rows: Vec<u32>,
    pub(super) geom: Vec<u32>,
    pub(super) catalogue: Catalogue,
    index: std::cell::RefCell<Branches>,
    links: Vec<u32>,
    ids: Vec<u32>,
    coords: Vec<f64>,
}
struct Branches(branches::host::Session);
impl Default for Branches {
    fn default() -> Self {
        let mut owner=branches::host::Session::new(1).unwrap();
        owner.create(0).unwrap();
        Self(owner)
    }
}
impl Drop for Branches {
    fn drop(&mut self) { self.0.destroy(0).unwrap(); }
}
impl Default for Forest {
    fn default() -> Self {
        Self { catalogue: Default::default(), rows: vec![0;8], geom: vec![], index: Default::default(), links: vec![0], ids: vec![], coords: vec![] }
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
        let mut links=vec![0;1+2*count];
        let mut ids=vec![0;count];
        let mut coords=vec![0.;2*count];
        let mut index=Branches::default();
        if !index.0.stage(0,&rows,&geom,&mut links,&mut ids,&mut coords).unwrap() { return Err(25); }
        Ok(Self{rows,geom,catalogue:Default::default(),index:index.into(),links,ids,coords})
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
    fn update(&mut self, shot:&Forest, whole:bool, scale:f64,
              dirty:&[u32], removed:impl Iterator<Item=u32>) -> &[u32] {
        let removed:Vec<_>=removed.collect();
        let n=(shot.ids.len()+1).max(self.keys.len());
        self.keys.resize(n,0);
        self.grid.resize(3*n,0.);
        self.changed.resize(n,0);
        let count=k::scene_sparse_update(&mut self.keys,&mut self.grid,&shot.ids,&shot.links,&shot.coords,whole,
            scale,dirty,&removed,&mut vec![0;3*n],&mut vec![0.;2*n],&mut vec![0;dirty.len()],
            &mut vec![0;n.max(dirty.len())],&mut self.changed).unwrap();
        &self.changed[..count as usize]
    }
    fn frame(&self,parent:Option<u32>,rect:[f64;4]) -> [f64;4] {
        let mut out=[0;4];
        assert!(k::apple_snapshot_pixels(&self.keys,&self.grid,parent.is_some(),
            parent.unwrap_or_default(),&rect.map(f64::to_bits),&mut out).unwrap());
        out.map(f64::from_bits)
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
    Err(message(false,node,name))
}
fn message(scene:bool,node:u32,value:Option<&str>) -> String {
    let text=value.unwrap_or_default().as_bytes();
    let mut bytes=vec![0;text.len()+128];
    let size=k::apple_snapshot_message(scene,cfg!(exact_host_appkit),value.is_some(),
        node,text,&mut bytes).unwrap();
    assert!(size>0 && size<=bytes.len() as u64);
    bytes.truncate(size as usize);
    String::from_utf8(bytes).unwrap()
}
