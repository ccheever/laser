// Lend the per-size and per-view prefixes to K. Only the command
// sink converts a resource token to a GPU handle.
use crate::rc_native as k;
#[derive(Default)]
struct Bucket {
    header:k::RcAttachmentSize,
    rows:Vec<k::RcSampleTarget>,
}
struct Acquisitions {
    owner:u32,
    rows:Vec<k::RcAcquisition>,
}
fn samples(mode:&k::RcSampleMode)->SampleCount{
    match mode.count {
        #[cfg(not(target_arch="wasm32"))]
        2=>SampleCount::Two,
        4=>SampleCount::Four,
        _=>unreachable!(),
    }
}
fn size_key([w,h]:[u32;2])->u64{k::rc_msaa_size(w,h).unwrap()}
fn token<T>(h:Handle<T>)->u64{u64::from(h.index)|(u64::from(h.generation)<<32)}
fn handle<T>(id:u64)->Handle<T>{Handle::new(id as u32,(id>>32) as u32)}
fn destroy(w:&mut Writer,row:k::RcSampleTarget){
    w.destroy(Kind::TextureView,handle::<TextureView>(row.view));
    w.destroy(Kind::Texture,handle::<Texture>(row.texture));
}

fn attach(gpu:&mut Gpu,w:&mut Writer,view:u32,size:[u32;2],format:Format)->Handle<TextureView>{
    let scan=gpu.fault(RenderFault::MsaaScansViews);
    let key=size_key(size);
    let msaa=gpu.msaa.as_deref_mut().expect("MSAA is enabled");
    let empty=Bucket::default();
    let bucket=msaa.targets.get(key).unwrap_or(&empty);
    let found=k::rc_msaa_target(&bucket.header,&bucket.rows,format as u32).unwrap();
    #[cfg(debug_assertions)]
    {assert!(k::rc_sample_account(&mut msaa.mode,found>>32).unwrap());}
    let samples=samples(&msaa.mode);
    let (texture,made)=match bucket.rows.get(found as u32 as usize) {
        Some(t)=>(handle(t.texture),handle(t.view)),
        None=>{
            let usage=if gpu.transient {TextureUsage::RENDER_ATTACHMENT|TextureUsage::TRANSIENT}
                else {TextureUsage::RENDER_ATTACHMENT};
            gpu.make_texture_sampled::<false>(w,size,format,usage,samples,1)
        }
    };
    let msaa=gpu.msaa.as_deref_mut().unwrap();
    let mut visit=|held:&Acquisitions|{
        let result=k::rc_msaa_seen(&held.rows,held.owner,view,token(texture)).unwrap();
        #[cfg(debug_assertions)]
        {assert!(k::rc_sample_account(&mut msaa.mode,result>>1).unwrap());}
        result&1!=0
    };
    let present=if scan {
        msaa.acquired.values.iter().flatten().any(visit)
    } else {
        msaa.acquired.get(u64::from(view)).is_some_and(&mut visit)
    };
    if present{return made}
    let_go_untargeted(gpu,w,view,Some((size,format)));
    let msaa=gpu.msaa.as_deref_mut().unwrap();
    let owner=u64::from(view);
    let mut held=msaa.acquired.remove(owner).unwrap_or_else(||Acquisitions{owner:view,rows:Vec::new()});
    let used=held.rows.len();
    held.rows.push(Default::default());
    assert!(k::rc_msaa_append(&mut held.rows,used.try_into().unwrap(),size[0],size[1],
        format as u32,token(texture)).unwrap());
    let entry=held.rows[used];
    msaa.acquired.put(owner,held);
    if msaa.targets.get(key).is_none(){msaa.targets.put(key,Bucket::default());}
    let bucket=msaa.targets.get_mut(key).unwrap();
    let n=k::rc_msaa_slot(&bucket.header,&bucket.rows,entry.texture).unwrap() as usize;
    let prior=bucket.rows.get(n).map_or(0,|row|row.views);
    let expected=k::rc_msaa_views(prior,true).unwrap();
    if n==bucket.rows.len(){bucket.rows.push(Default::default());}
    assert!(k::rc_msaa_pin(&mut bucket.header,&mut bucket.rows,&entry,token(made)).unwrap());
    assert_eq!(u64::from(bucket.rows[n].views),expected);
    made
}

fn let_go(msaa:&mut Msaa,w:&mut Writer,key:u64,texture:u64){
    let Some(bucket)=msaa.targets.get_mut(key) else{return};
    let n=k::rc_msaa_slot(&bucket.header,&bucket.rows,texture).unwrap() as usize;
    let Some(target)=bucket.rows.get(n) else{return};
    let expected=k::rc_msaa_views(target.views,false).unwrap();
    match k::rc_msaa_drop(&mut bucket.header,&mut bucket.rows,texture).unwrap(){
        1=>assert_eq!(u64::from(bucket.rows[n].views),expected),
        2=>{
            assert_eq!(expected,0);
            destroy(w,bucket.rows.pop().unwrap());
            if bucket.header.live==0{msaa.targets.remove(key);}
        }
        _=>unreachable!(),
    }
}

fn release(msaa:&mut Msaa,w:&mut Writer,view:u32,at:Option<[u32;2]>,[all,depth]:[bool;2]){
    let Some(mut held)=msaa.acquired.remove(u64::from(view)) else{return};
    let [x,y]=at.unwrap_or_default();
    let mut used=0;
    for i in 0..held.rows.len(){
        let row=held.rows[i];
        let matches=k::rc_msaa_release(at.is_none(),x,y,row.width,row.height).unwrap();
        let action=k::rc_msaa_action(true,all,depth,row.format==Format::Depth32Float as u32,matches,true,true).unwrap();
        let result=k::rc_msaa_compact(&mut held.rows,i as u32,used,action).unwrap();
        used=(result>>1) as u32;
        if result&1!=0{let_go(msaa,w,size_key([row.width,row.height]),row.texture);}
    }
    held.rows.truncate(used as usize);
    if used!=0{msaa.acquired.put(u64::from(view),held);}
}

fn let_go_untargeted(gpu:&mut Gpu,w:&mut Writer,view:u32,drawing:Option<([u32;2],Format)>){
    let all=gpu.fault(RenderFault::MsaaKeptBySize);
    let msaa=gpu.msaa.as_deref_mut().expect("MSAA is enabled");
    let Some(mut held)=msaa.acquired.remove(u64::from(view)) else{return};
    let named=gpu.named.as_deref().and_then(|named|named.views.get(view));
    let mut used=0;
    for i in 0..held.rows.len(){
        let row=held.rows[i];
        let size=[row.width,row.height];
        let key=size_key(size);
        let alive=msaa.targets.get(key).is_some_and(|b|
            k::rc_msaa_slot(&b.header,&b.rows,row.texture).unwrap()!=b.header.live);
        let depth=row.format==Format::Depth32Float as u32;
        let keep=k::rc_msaa_keep(
            drawing.is_some_and(|(s,f)|s==size&&f as u32==row.format),depth,
            row.format==gpu.target_format as u32,
            gpu.attachments.get(size).is_some_and(|r|r.users[0]>0),
            named.is_some_and(|targets|targets.values().any(|t|t.size==size&&t.format as u32==row.format))).unwrap();
        let action=k::rc_msaa_action(false,all,false,depth,false,alive,keep).unwrap();
        let result=k::rc_msaa_compact(&mut held.rows,i as u32,used,action).unwrap();
        used=(result>>1) as u32;
        if result&1!=0{let_go(msaa,w,key,row.texture);}
    }
    held.rows.truncate(used as usize);
    if used!=0{msaa.acquired.put(u64::from(view),held);}
}

fn retired(gpu:&mut Gpu,w:&mut Writer,size:[u32;2],view:Option<u32>){
    let action=k::rc_sample_retire(view.is_some(),gpu.attachments.get(size).is_some()).unwrap();
    if action&1!=0{let_go_untargeted(gpu,w,view.unwrap(),None);}
    if action&2!=0{
        if let Some(bucket)=gpu.msaa.as_deref_mut().unwrap().targets.remove(size_key(size)){
            for row in bucket.rows {destroy(w,row)}
        }
    }
}
