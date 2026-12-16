// These bridges borrow typed values only for the duration of a call.
// Packing and lifetime policy live in presentation and multisample.
fn identity<T>(h:Handle<T>)->u64{u64::from(h.index)|(u64::from(h.generation)<<32)}
fn typed<T>(id:u64)->Handle<T>{Handle::new(id as u32,(id>>32) as u32)}
impl TargetKey{
    fn key(self)->u64{
        match self{
            Self::Surface(n)=>k::rc_present_key(n,true),
            Self::Texture(n)=>k::rc_present_key(n,false),
        }.unwrap()
    }
}
#[derive(Default)]
struct Sizes(ResourceIndex<Attachments>);
impl Sizes{
    fn key([w,h]:[u32;2])->u64{k::rc_msaa_size(w,h).unwrap()}
    fn get(&self,s:[u32;2])->Option<&Attachments>{self.0.get(Self::key(s))}
    fn get_mut(&mut self,s:[u32;2])->Option<&mut Attachments>{self.0.get_mut(Self::key(s))}
    fn set(&mut self,s:[u32;2],v:Attachments){assert!(self.0.put(Self::key(s),v).is_none());}
    fn erase(&mut self,s:[u32;2]){assert!(self.0.remove(Self::key(s)).is_some());}
}
impl Attachments{
    fn loan(&self)->Option<Attachment>{
        (self.depth.view!=0).then(||(typed(self.depth.texture),typed(self.depth.view)))
    }
}
