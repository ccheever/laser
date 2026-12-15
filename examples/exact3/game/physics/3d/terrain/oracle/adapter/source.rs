use super::*;
use exact_game_physics_sources::Triangle;
use group_bridge as kt;

fn words(p:V)->[u32;3]{[p.x,p.y,p.z].map(f32::to_bits)}
fn direction(r:kt::P3Direction)->Option<V>{
    r.found.then_some(V::new(r.dir.x,r.dir.y,r.dir.z))
}
fn vector(p:V)->kt::GMV3{kt::GMV3{x:p.x,y:p.y,z:p.z}}

fn closest_normal(request:V,cuts:&[V])->Option<V>{
    let data=cuts.iter().copied().flat_map(words).collect::<Vec<_>>();
    direction(kt::p3_source_closest(vector(request),&data).unwrap())
}
impl TriMesh3D{
    pub(crate) fn source_patch(faces:&[Triangle])->Result<Self,StepError>{
        let n=u32::try_from(faces.len()).map_err(|_|StepError::Overflow("source vertices"))?;
        let mut input=vec![n];
        for face in faces{
            for p in face.points{input.extend(p.map(f32::to_bits));}
            for f in face.features{input.extend([f.ordinal,f.exposed as u32]);}
            for j in 0..3{
                input.extend([face.neighbors[j].is_some() as u32,face.fans[j].len().try_into().unwrap()]);
                for p in face.neighbors[j].iter().chain(&face.fans[j]){input.extend(p.map(f32::to_bits));}
            }
        }
        let layout=kt::p3_source_layout(&input).unwrap();
        match layout.status{
            0=>{},
            8=>return Err(StepError::Overflow("source vertices")),
            _=>panic!("invalid source loan"),
        }
        let mut store=vec![0;layout.words as usize];
        let mut tmp=vec![0;2*layout.count as usize];
        match kt::p3_source_patch(&input,&mut store,&mut tmp).unwrap(){
            0=>{},
            4=>return Err(StepError::Invalid("triangle area")),
            _=>panic!("source patch loan"),
        }
        let mut mesh=Self::project(store);
        let visible=layout.count as usize;
        mesh.normals.truncate(visible);
        mesh.neighbors.truncate(visible);
        mesh.interior.truncate(visible);
        mesh.incident.truncate(3*visible);
        Ok(mesh)
    }
    pub(super) fn source_normal(&self,i:usize,feature:usize,request:V)->Option<V>{
        direction(kt::p3_source_normal(&self.store,i.try_into().unwrap(),feature.try_into().unwrap(),vector(request)).unwrap())
    }
}
