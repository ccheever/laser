use crate::kernel::*;







use crate::{validate_android_media_uri, MediaKind, PhotosError, PhotosSession, PACKAGE_ID};
use exact_module_door::lease::{Admission, HostCoordinatorRegistry, LeaseId, WaiterId};
use exact_module_door::{CallOrigin, DoorError, ModuleDoor};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as Json};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub enum DoorCallOutcome {


    Settled(Json, Woken),
    Queued {
        request_id: u64,
        waiter: WaiterId,
    },
}

pub type Woken = Vec<(u64, LeaseId)>;

pub const MAX_SCHEMA_SELECTION: usize = 64;

pub const DEFAULT_MAX_FILE_BYTES: u64 = 50 * 1024 * 1024;

pub const ALLOWED_IMAGE_MIMES: &[&str] = &[
    "image/jpeg",
    "image/png",
    "image/webp",
    "image/heic",
    "image/heif",
    "image/gif",
];

pub const ALLOWED_VIDEO_MIMES: &[&str] = &["video/mp4", "video/quicktime", "video/webm"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PickPolicy {
    pub max_count: usize,
    pub max_bytes_per_item: u64,
    pub allow_images: bool,
    pub allow_videos: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PickedAttachment {
    pub id: String,
    pub kind: MediaKind,
    pub mime_type: String,
    pub byte_len: u64,
    pub staged_path: PathBuf,
}


impl Default for PickPolicy{
 fn default()->Self{Self{max_count:16,max_bytes_per_item:DEFAULT_MAX_FILE_BYTES,allow_images:true,allow_videos:true}}
}
fn mime(s:&str,bytes:u64,p:&PickPolicy)->Result<(MediaKind,String),PhotosError>{
 let mut buf=vec![0;s.len()+100];
 let v=ph_mime(s.as_bytes(),bytes,p.max_bytes_per_item,p.allow_images,p.allow_videos,&mut buf).unwrap();
 buf.truncate(v as u32 as usize);
 let text=String::from_utf8(buf).unwrap();
 match v>>32{
 1=>Ok((MediaKind::Image,text)),2=>Ok((MediaKind::Video,text)),
 3=>Err(PhotosError::UnsupportedMime(text)),
 4=>Err(PhotosError::FileTooLarge{bytes,limit:p.max_bytes_per_item}),_=>unreachable!()}
}
pub fn validate_mime_and_size(s:&str,bytes:u64,p:&PickPolicy)->Result<MediaKind,PhotosError>{mime(s,bytes,p).map(|v|v.0)}
type Reply=Result<Json,DoorError>;
pub struct NativePhotosHost{
 s:[u64;6],dir:PathBuf,policy:PickPolicy,loads:PhotosSession,items:Vec<PickedAttachment>,queue:Vec<u64>,resumed:Vec<(u64,Reply)>
}
impl NativePhotosHost{
 pub fn new(id:u64,generation:u64,root:impl AsRef<Path>,policy:PickPolicy)->Self{
 let mut s=[id,generation,policy.max_count as u64,0,0,0];
 let mut dst=[0;80];
 let n=ph_stage(&mut s,0,&[],&[],0,&mut dst).unwrap();
 let dir=root.as_ref().join(std::str::from_utf8(&dst[..n as usize]).unwrap());
 Self{s,dir,policy,loads:PhotosSession::default(),items:vec![],queue:vec![0;9],resumed:vec![]}
 }
 pub fn session_id(&self)->u64{self.s[0]}
 pub fn generation(&self)->u64{self.s[1]}
 pub fn is_destroyed(&self)->bool{self.s[5]!=0}
 pub fn staging_dir(&self)->&Path{&self.dir}
 pub fn staged_attachments(&self)->&[PickedAttachment]{&self.items[..self.s[3]as usize]}
 pub fn stage_picked_bytes(&mut self,request:u64,id:&str,s:&str,bytes:&[u8],uri:Option<&str>)->Result<PickedAttachment,PhotosError>{
 match ph_stage(&mut self.s,1,id.as_bytes(),&[],0,&mut []).unwrap(){
 1=>return Err(PhotosError::Destroyed),
 2=>return Err(PhotosError::InvalidAssetId(format!("asset id `{id}` must be 1..=256 safe ASCII characters without traversal"))),
 3=>return Err(PhotosError::SelectionLimitExceeded{count:self.s[3]as usize+1,limit:self.s[2]as usize}),_=>{}}
 self.loads.begin_load(request,uri)?;
 let answer=self.write(id,s,bytes,uri);self.loads.cancel_load(request);answer
 }
 fn write(&mut self,id:&str,s:&str,bytes:&[u8],uri:Option<&str>)->Result<PickedAttachment,PhotosError>{
 let byte_len=bytes.len()as u64;
 let (kind,mime_type)=mime(s,byte_len,&self.policy)?;
 if let Some(u)=uri{
 if ph_stage(&mut self.s,2,&[],u.as_bytes(),kind as u32+1,&mut []).unwrap()==4{return Err(PhotosError::UnsupportedMime("Android MediaStore URI kind does not match MIME type".into()))}
 }
 let io=|e:std::io::Error|PhotosError::Io(e.to_string());
 fs::create_dir_all(&self.dir).map_err(io)?;
 let mut buf=[0;300];
 let n=ph_stage(&mut self.s,3,id.as_bytes(),&[],0,&mut buf).unwrap();
 let staged_path=self.dir.join(std::str::from_utf8(&buf[..n as usize]).unwrap());
 fs::write(&staged_path,bytes).map_err(io)?;
 let item=PickedAttachment{id:id.into(),kind,mime_type,byte_len,staged_path};
 self.items.push(item.clone());ph_stage(&mut self.s,4,&[],&[],0,&mut []).unwrap();Ok(item)
 }
 fn queued(&mut self,op:u32,id:u64,action:u64)->u64{
 loop{let n=ph_queue(&mut self.queue,op,id,action).unwrap();
 if n!=u64::MAX{return n}
 self.queue.resize(self.queue.len()*2,0)}
 }
 pub fn call_through_door(&mut self,d:&mut ModuleDoor,c:&mut HostCoordinatorRegistry,operation:&str,args:BTreeMap<String,Json>,owner:u64,origin:CallOrigin,active:bool,fg:bool)->Result<DoorCallOutcome,DoorError>{
 let action=ph_operation(self.is_destroyed(),operation.as_bytes()).unwrap();
 if action==4{return Err(DoorError::SessionDestroyed{session_id:self.session_id()})}
 let (ctx,a)=d.admit_call(c,PACKAGE_ID,operation,&args,owner,origin,active,fg,false,None,None)?;
 let request_id=ctx.request_id;
 if let Admission::Queued(waiter)=a{self.queued(1,request_id,action);return Ok(DoorCallOutcome::Queued{request_id,waiter})}
 let r=self.run(action,operation);
 let w=d.deliver_reply(c,request_id,&wire(&r))?;
 let other=self.drain_woken(d,c,w);
 r.map(|v|DoorCallOutcome::Settled(v,other))
 }
 fn run(&self,action:u64,name:&str)->Reply{
 if self.is_destroyed(){return Err(DoorError::SessionDestroyed{session_id:self.session_id()})}
 match action{
 1=>Ok(Json::Array(self.staged_attachments().iter().map(|v|{
 let mut dst=[0;320];let n=ph_asset_json(v.id.as_bytes(),v.kind as u32+1,&mut dst).unwrap();
 serde_json::from_slice(&dst[..n as usize]).unwrap()
 }).collect())),
 2=>Err(DoorError::Custom{code:"OutOfBeta".into(),message:"queryLibrary belongs to the `library` slice, outside the `picker` Beta slice (LLP 1209.003 D1); use pickMedia".into()}),
 _=>Err(DoorError::Custom{code:"UnknownOperation".into(),message:format!("unsupported photos operation `{name}`")})
 }
 }
 pub fn drain_woken(&mut self,d:&mut ModuleDoor,c:&mut HostCoordinatorRegistry,w:Woken)->Woken{
 let mut other=vec![];let mut wakes=std::collections::VecDeque::from(w);
 while let Some((id,lease))=wakes.pop_front(){
 let action=self.queued(2,id,0);
 if action==0{if d.holds_grant(id,lease){other.push((id,lease))}continue}
 let mut r=self.run(action,"");
 match d.deliver_reply(c,id,&wire(&r)){Ok(next)=>wakes.extend(next),Err(e)=>r=Err(e)}
 self.resumed.push((id,r));
 }
 other
 }
 pub fn take_resumed(&mut self)->Vec<(u64,Reply)>{std::mem::take(&mut self.resumed)}
 pub fn cancel_queued(&mut self,d:&mut ModuleDoor,c:&mut HostCoordinatorRegistry,id:u64)->Option<Woken>{
 if self.queued(2,id,0)==0{return None}
 let w=d.cancel_call(c,id);Some(self.drain_woken(d,c,w))
 }
 pub fn destroy_through_door(&mut self,d:&mut ModuleDoor,c:&mut HostCoordinatorRegistry)->Woken{
 let mut w=vec![];
 while self.queued(0,0,0)>0{
 let id=self.queued(3,0,0);self.queued(2,id,0);w.extend(d.cancel_call(c,id))}
 self.destroy();w.retain(|&(id,lease)|d.holds_grant(id,lease));w
 }
 pub fn destroy(&mut self){
 ph_stage(&mut self.s,5,&[],&[],0,&mut []).unwrap();self.loads.destroy();
 for v in self.items.drain(..){let _=fs::remove_file(v.staged_path);}
 let _=fs::remove_dir_all(&self.dir);
 }
}
fn wire(r:&Reply)->Result<Json,String>{r.clone().map_err(|e|format!("{e:?}"))}
