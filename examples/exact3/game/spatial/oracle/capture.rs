use super::*;
use std::{cell::RefCell,io::{BufWriter,Write},fs::File};
thread_local! {
    static STREAM: RefCell<BufWriter<File>> = RefCell::new(BufWriter::new(File::create(std::thread::current().name().unwrap().replace("::","-")).unwrap()));
}
fn emit(words: &[u32]) {
    STREAM.with(|out| {
        let mut writer=out.borrow_mut();
        for word in words {writer.write_all(&word.to_le_bytes()).unwrap();}
    })
}
fn point(p:Vec3){emit(&[p.x.to_bits(),p.y.to_bits(),p.z.to_bits()]);}
fn entity(e:Entity){emit(&[e.index,e.generation]);}
pub fn placement(p:Pose,m:Option<[[f32;4];4]>,o:Vec3,h:Vec3,b:Aabb) {
    emit(&[m.is_some() as u32]);
    point(p.translation); point(Vec3::new(p.rotation.x,p.rotation.y,p.rotation.z));
    emit(&[p.rotation.w.to_bits()]);point(p.scale);point(o);point(h);
    for v in m.unwrap_or_default() {point(Vec3::new(v[0],v[1],v[2]));}
    point(b.min);point(b.max)
}
pub fn world(rows:&[(Entity,Aabb,u32)]) {
    emit(&[u32::MAX,u32::try_from(rows.len()).unwrap()]);
    for &(e,b,mask) in rows {entity(e);emit(&[mask]);point(b.min);point(b.max);}
}
pub trait Answer {fn save(&self);}
impl Answer for Entity {fn save(&self){entity(*self)}}
impl Answer for Near {fn save(&self){entity(self.entity);emit(&[self.distance.to_bits()]);}}
impl Answer for Hit {fn save(&self){entity(self.entity);emit(&[self.distance.to_bits()]);point(self.point);point(self.normal);}}
pub fn request<T:Answer>(kind:u32,a:Vec3,b:Vec3,max:Option<f32>,k:usize,f:&Made,answer:&[T]) {
    emit(&[kind]);point(a);point(b);
    emit(&[max.map_or(u32::MAX,f32::to_bits),u32::try_from(k).unwrap(),f.every as u32,f.layers]);
    if let Some(e)=f.except {entity(e)} else {emit(&[u32::MAX;2])}
    emit(&[u32::try_from(answer.len()).unwrap()]);
    for v in answer {v.save();}
}
pub trait Inspect {fn inspect_candidates(self,p:Vec3,k:usize)->Self;}
impl Inspect for Vec<Entity> {
    fn inspect_candidates(self,p:Vec3,k:usize)->Self {
        request(5,p,Vec3::ZERO,None,k,&Made::ALL,&self);
        self
    }
}
fn snapshot(v:&spatial::View,all:&[Entity]) {
    world(&all.iter().filter_map(|&e| Some((e,v.bounds(e)?,v.reader().get::<Layers>(e).map_or(u32::MAX,|x|x.0)))).collect::<Vec<_>>());
}
pub fn layers(v:&spatial::View,all:&[Entity]){
    snapshot(v,all);
    let o=Vec3::new(0.,0.5,0.5);
    for mask in [None,Some(1),Some(u32::MAX),Some(0)] {
        let f=mask.map_or(Filter::ALL,Filter::layers);
        let m=Made{filter:f,every:mask.is_none(),layers:mask.unwrap_or(u32::MAX),except:None};
        request(0,o,Vec3::ZERO,Some(10.),0,&m,&v.within(o,10.,f));
        request(1,o,Vec3::splat(9.),None,0,&m,&v.in_box(o,Vec3::splat(9.),f));
        request(2,o,Vec3::ZERO,None,10,&m,&v.nearest(o,None,10,f));
        request(3,o,Vec3::X,None,0,&m,&v.ray(o,Vec3::X,None,f));
        request(4,o,Vec3::X,None,0,&m,v.ray_first(o,Vec3::X,None,f).as_slice());
    }
}
pub fn changed(v:&spatial::View,all:&[Entity]){
    snapshot(v,all);
    let m=Made{filter:Filter::layers(8),every:false,layers:8,except:None};
    request(0,Vec3::ZERO,Vec3::ZERO,Some(10.),0,&m,&v.within(Vec3::ZERO,10.,m.filter));
    request(0,Vec3::ZERO,Vec3::ZERO,Some(5.),0,&Made::ALL,&v.within(Vec3::ZERO,5.,Filter::ALL));
}

// Seeded edits use real, live handles. Preserve neighbors in insertion order
// to catch changes even though callers need only set equality.
#[test]
fn graph() {
    let mut sim=Sim::new::<Scattered>(Scatter{seed:31,entities:40,flat:false},5,Identity::default()).unwrap();
    sim.edit(|w| {
        let entities=boxes(w);
        assert!(entities.len()>=8);
        let mut grid=spatial::OverlapGrid::<Two>::default();
        let mut rng=Rng(0x5eeda);
        let mut instructions=Vec::<u32>::new();
        let mut answers=Vec::<u32>::new();
        for i in 0..64 {
            let e=entities[rng.below(8) as usize].0;
            let c=rng.point(2.,true);
            let b=Aabb{min:c-Vec3::splat(0.75),max:c+Vec3::splat(0.75)};
            let margin=Vec3::splat(0.3);
            let row=[9,e.index,e.generation,u32::MAX,b.min.x.to_bits(),b.min.y.to_bits(),b.min.z.to_bits(),b.max.x.to_bits(),b.max.y.to_bits(),b.max.z.to_bits(),margin.x.to_bits(),margin.y.to_bits(),margin.z.to_bits()];
            if i%7==6 {
                grid.remove(e.index);
                let mut drop=row;drop[0]=7;
                instructions.extend(drop);
            } else {
                grid.update(w,e,b,margin);
                instructions.extend(row);
                if i%5==0 {
                    let mut tight=row;
                    tight[4]=(b.min.x+0.125).to_bits();
                    grid.update(w,e,Aabb{min:b.min+Vec3::new(0.125,0.,0.),max:b.max},margin);
                    instructions.extend(tight);
                }
            }
            for id in [e.index,entities[(i+1)%8].0.index] {
                instructions.extend([10,id,0,0,0,0,0,0,0,0,0,0,0]);
                let near=grid.neighbors(id);
                answers.push(u32::try_from(near.len()).unwrap());
                answers.extend(near);
            }
            let mut found=Vec::new();
            grid.query(w,b,|e|found.push(e));
            instructions.extend([1,row[4],row[5],row[6],row[7],row[8],row[9],u32::MAX,0,1,u32::MAX,u32::MAX,u32::MAX]);
            answers.push(u32::try_from(found.len()).unwrap());
            for id in found {answers.extend([id.index,id.generation]);}
        }
        emit(&[u32::try_from(instructions.len()).unwrap()/13,u32::try_from(answers.len()).unwrap()]);
        emit(&instructions);emit(&answers);
    })
}
pub fn tick(){emit(&[u32::MAX-1]);}
