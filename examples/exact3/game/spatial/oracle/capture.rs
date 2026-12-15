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
    emit(&[u32::MAX,rows.len() as u32]);
    for &(e,b,mask) in rows {entity(e);emit(&[mask]);point(b.min);point(b.max);}
}
pub trait Answer {fn save(&self);}
impl Answer for Entity {fn save(&self){entity(*self)}}
impl Answer for Near {fn save(&self){entity(self.entity);emit(&[self.distance.to_bits()]);}}
impl Answer for Hit {fn save(&self){entity(self.entity);emit(&[self.distance.to_bits()]);point(self.point);point(self.normal);}}
pub fn request<T:Answer>(kind:u32,a:Vec3,b:Vec3,max:Option<f32>,k:usize,f:&Made,answer:&[T]) {
    emit(&[kind]);point(a);point(b);
    emit(&[max.map_or(u32::MAX,f32::to_bits),k as u32,f.every as u32,f.layers]);
    if let Some(e)=f.except {entity(e)} else {emit(&[u32::MAX;2])}
    emit(&[answer.len() as u32]);
    for v in answer {v.save();}
}
