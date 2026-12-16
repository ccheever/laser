// Typed bridge to the producer callbacks, pose store and GPU writer.
use super::*;
use crate::poses::ViewKey;
use crate::producer::{FrameAt, Registrar};
use crate::records::Store;
use crate::Renderer;
use exact_game_core::math::Pose;
use exact_game_core::{Owner, ViewId};

fn id<T>(h: Handle<T>) -> u64 {
    u64::from(h.index) | (u64::from(h.generation) << 32)
}
fn handle<T>(value:u64) -> Handle<T> {
    Handle::new(value as u32,(value>>32) as u32)
}

pub(crate) type Step = fn(&mut Renderer, Option<&mut Writer>, ViewId, f32) -> bool;
pub(crate) struct Declaration {
    words:[u64;30],
    used:u32,
    pub layout:fn(&Declaration,&mut Vec<BindingLayout>)->Box<Buffers>,
}
pub(crate) struct Buffers {
    rows:Box<[u64]>,
    views:Vec<[u64;13]>,
    pub pick:fn(&Buffers,u32)->Handle<BindGroup>,
}

fn layout(d:&Declaration, entries:&mut Vec<BindingLayout>)->Box<Buffers>{
    let rows=&d.words[..d.used as usize];
    for row in rows.chunks_exact(3) {
        let stage=match row[2] {
            1=>Stages::Vertex,2=>Stages::Fragment,3=>Stages::VertexFragment,4=>Stages::Compute,
            _=>unreachable!(),
        };
        entries.push(storage(row[0] as u32,stage));
    }
    Box::new(Buffers{rows:rows.into(),views:Vec::new(),pick:|b,v|{
        let group=crate::rc_native::rc_view_pick(b.views.as_flattened(),v).unwrap();
        assert_ne!(group,0,"prepared view");
        handle(group)
    }})
}

impl Registrar<'_> {
    pub fn frame_buffer(&mut self,binding:u32,bytes:u64,stage:Stages){
        let d=self.registered.buffers.get_or_insert_with(||Box::new(Declaration{words:[0;30],used:0,layout}));
        let stage=match stage {
            Stages::Vertex=>1,Stages::Fragment=>2,Stages::VertexFragment=>3,Stages::Compute=>4,
        };
        if !crate::rc_native::rc_frame_declare(&d.words[..d.used as usize],binding,bytes,stage).unwrap(){
            crate::refusal::frame_buffer()
        }
        d.used=crate::rc_native::rc_frame_push(&mut d.words,d.used,binding,bytes,stage).unwrap();
        assert_ne!(d.used,0);
        self.registered.admit[2]=Some(|r,registered|{
            let d=registered.buffers.as_ref().expect("declared buffers");
            let rows=&d.words[..d.used as usize];
            let bindings=registered.textures.iter().map(|t|t.binding)
                .chain(registered.arrays.iter().map(|a|a.binding))
                .chain(registered.samplers.iter().map(|s|s.0));
            for other in std::iter::once(0).chain(bindings) {
                if crate::rc_native::rc_frame_conflict(rows,registered.pixel.is_some(),other).unwrap(){
                    crate::refusal::frame_buffer();
                }
            }
            r.frame_step=Some(step);
        });
    }
}

pub struct FramePosePair {
    keys:[u8;80],
    pair:Option<[Pose;2]>,
}
impl Default for FramePosePair {
    fn default()->Self{Self{keys:[0;80],pair:None}}
}
impl FramePosePair {
    fn read(&mut self,poses:&Poses,before:Pose,now:Pose)->(Pose,Pose){
        let a=crate::poses::encode(&before);
        let b=crate::poses::encode(&now);
        let plan=crate::rc_native::rc_view_cached(&mut self.keys,self.pair.is_some(),&a,&b).unwrap();
        let read=|n:u32,p|match n {
            0=>poses.admit(p),
            1|2=>self.pair.unwrap()[(n-1) as usize],
            _=>unreachable!(),
        };
        let before=read(plan&3,before);
        let now=match plan>>2 { 3=>before,n=>read(n,now) };
        self.pair=Some([before,now]);
        (before,now)
    }
}
pub struct FrameData<'a> {
    store:&'a Store,
    poses:&'a Poses,
    rows:&'a [u64],
    buffers:&'a [u64],
    writer:&'a mut Writer,
    fresh:bool,
    moving:bool,
    now_only:bool,
    raw:bool,
}
impl FrameData<'_> {
    #[cfg(debug_assertions)]
    pub fn records(&self)->u32 {self.store.len(None)}
    pub fn fresh(&self)->bool {self.fresh}
    pub fn pair(&self,scope:Option<ViewId>,owner:&Owner,part:u32)->Option<(Pose,Pose)>{
        let record=self.store.get(&(scope,owner.clone(),part));
        let action=crate::rc_native::rc_view_pair(record.is_some(),false,self.raw,self.now_only).unwrap();
        match action {
            0=>None,
            1=>Some(self.poses.pair(record.unwrap().pose)),
            2=>Some(self.poses.drawn_pair(record.unwrap().pose)),
            3=>{let (_,now)=self.poses.drawn_pair(record.unwrap().pose);Some((now,now))}
            _=>unreachable!(),
        }
    }
    pub fn retained_pair(&self,scope:Option<ViewId>,owner:&Owner,part:u32,
        cache:&mut FramePosePair)->Option<(Pose,Pose)> {
        let record=self.store.get(&(scope,owner.clone(),part));
        let action=crate::rc_native::rc_view_pair(record.is_some(),true,self.raw,self.now_only).unwrap();
        if action==0{return None}
        let (before,now)=self.poses.pair(record.unwrap().pose);
        Some(cache.read(self.poses,match action{2=>before,3=>now,_=>unreachable!()},now))
    }
    pub fn write(&mut self,binding:u32,offset:u64,bytes:&[u8]){
        let row=crate::rc_native::rc_frame_data_write(self.rows,binding,offset,bytes.len() as u64).unwrap();
        if row==0{crate::refusal::frame_write()}
        self.writer.write(handle(self.buffers[row as usize-1]),offset,bytes)
    }
    pub fn moving(&mut self){self.moving=true}
}

fn step(r:&mut Renderer,w:Option<&mut Writer>,view:ViewId,phase:f32)->bool {
    let Some(w)=w else {
        for b in r.gpu.made.iter_mut().filter_map(|m|m.extra.as_mut()){
            crate::rc_native::rc_view_forget(b.views.as_flattened_mut(),view.0).unwrap();
        }
        return false;
    };
    let seat=r.seats.get(ViewKey(view)).expect("synced view");
    let at=FrameAt{view,tick:r.tick,phase,pixels:seat.pixels,
        camera:crate::view::camera_at(&seat.camera.expect("camera"),seat.before.as_ref(),phase)};
    let shared=r.fault(RenderFault::FrameBufferShared);
    let now_only=r.fault(RenderFault::FramePoseNowOnly);
    #[cfg(debug_assertions)]
    let raw=r.fault(RenderFault::FramePoseRaw);
    #[cfg(not(debug_assertions))]
    let raw=false;
    let ignored=r.fault(RenderFault::FrameMotionIgnored);
    let mut moving=false;
    for (i,slot) in r.slots.iter_mut().enumerate(){
        let Some(mut held)=r.gpu.made[i].extra.take() else{continue};
        let payload=r.gpu.made[i].buffers[2].expect("prepared");
        let mut cursor=crate::rc_native::rc_view_begin(view.0,shared).unwrap();
        let action=loop {
            let action=crate::rc_native::rc_view_sweep(&mut cursor,held.views.as_flattened_mut(),id(payload.0)).unwrap();
            if action!=0{break action}
            let row=held.views[cursor.release as usize];
            w.destroy(Kind::BindGroup,handle::<BindGroup>(row[1]));
            for &b in &row[3..3+held.rows.len()/3]{
                w.destroy(Kind::Buffer,handle::<Buffer>(b));
            }
        };
        held.views.resize(cursor.kept as usize,[0;13]);
        let row=&mut held.views[cursor.selected as usize];
        let count=held.rows.len()/3;
        match action {
            1=>for (dst,d) in row[3..].iter_mut().zip(held.rows.chunks_exact(3)){
                *dst=id(r.gpu.buffer(w,d[1],BufferUsage::STORAGE));
            },
            2=>w.destroy(Kind::BindGroup,handle::<BindGroup>(row[1])),
            3=>(),
            _=>unreachable!(),
        }
        if matches!(action,1|2){
            let bytes=crate::rc_native::rc_view_bytes(slot.store.payloads.mirror.stride() as u64,payload.1).unwrap();
            let mut entries=r.gpu.made[i].bindings(payload.0,bytes,count+usize::from(r.pixel.is_some()));
            for (d,&buffer) in held.rows.chunks_exact(3).zip(&row[3..]){
                entries.push(whole(d[0] as u32,handle(buffer),d[1]));
            }
            let group=r.gpu.group(w,i,entries,r.pixel.as_deref());
            assert!(crate::rc_native::rc_view_commit(row,cursor.key,id(group),id(payload.0)).unwrap());
        }
        let mut out=FrameData{store:&slot.store,poses:&r.poses,rows:&held.rows,buffers:&row[3..3+count],
            writer:w,fresh:action==1,moving:false,now_only,raw};
        slot.producer.frame(&at,&mut out);
        moving=crate::rc_native::rc_view_motion(moving,out.moving,ignored).unwrap();
        r.gpu.made[i].extra=Some(held);
    }
    moving
}
