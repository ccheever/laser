use laser_k as k;
fn checked(result:u64)->Result<usize,IdError>{
    crate::encoding::compact(result).map(|n|n as usize)
}
fn size(width:u32,height:u32,stride:Option<usize>,actual:usize)->Result<usize,IdError>{
    let bytes_per_row=stride.unwrap_or(0);
    let r=k::idp_size(width,height,bytes_per_row as u64,actual as u64,usize::MAX as u64,stride.is_some()).unwrap();
    crate::encoding::value(k::idp_size_error(&r,width,height,bytes_per_row as u64,actual as u64).unwrap(),"",&[])?;
    Ok(r.packed as usize)
}
fn bin_words(records:usize)->Result<usize,IdError>{
    let err=IdError::InvalidGeometry("ID report exceeds the K slice limit");
    let n=k::idp_bin_words(u32::try_from(records).map_err(|_|err.clone())?).unwrap();
    if n==0 {return Err(err);}
    Ok(n as usize)
}
// Bound each ABI loan while retaining 64-bit offsets into the backing store.
const LOAN_BYTES:usize=1024*1024;
fn windows(width:u32,height:u32,area:k::IdpRegion)->impl Iterator<Item=k::IdpWindow> {
    let mut done=0;
    std::iter::from_fn(move ||{
        let w=k::idp_window(width,height,area,done,(LOAN_BYTES/4) as u32).unwrap();
        if w.count==0 {return None}
        done+=u64::from(w.count);
        Some(w)
    })
}
impl IdBuffer {
    pub fn from_rgba8(width:u32,height:u32,rgba:Vec<u8>)->Result<Self,IdError>{
        size(width,height,None,rgba.len())?;
        Ok(Self{width,height,rgba})
    }
    pub fn from_strided(width:u32,height:u32,bytes_per_row:usize,raw:&[u8])->Result<Self,IdError>{
        let mut rgba=vec![0;size(width,height,Some(bytes_per_row),raw.len())?];
        if bytes_per_row*height as usize>LOAN_BYTES {
            for w in windows(width,height,k::IdpRegion{x:0,y:0,w:width,h:height}) {
                let src=w.y as usize*bytes_per_row+w.x as usize*4;
                let dst=w.offset as usize*4;
                let n=w.count as usize*4;
                let used=k::idp_unpack(&raw[src..src+n],&mut rgba[dst..dst+n],n as u32,w.count).unwrap();
                assert_eq!(used as usize,n);
            }
            return Ok(Self{width,height,rgba})
        }
        let pitch=u32::try_from(bytes_per_row).map_err(|_|IdError::InvalidDimensions{width,height})?;
        let used=k::idp_unpack(&raw[..bytes_per_row*height as usize],&mut rgba,pitch,width).unwrap();
        if used as usize!=rgba.len(){return Err(IdError::InvalidDimensions{width,height});}
        Ok(Self{width,height,rgba})
    }
    pub fn from_readback(reply:&ReplyBody)->Result<Self,IdError>{
        let status=k::idp_readback(matches!(reply,ReplyBody::Readback{..}),
            matches!(reply,ReplyBody::Readback{format:Format::Rgba8Unorm,..})).unwrap();
        let formats=match reply {ReplyBody::Readback{format,..}=>std::slice::from_ref(format),_=>&[]};
        crate::encoding::value(k::idp_reply_error(status,0).unwrap(),"",formats)?;
        let ReplyBody::Readback{width,height,bytes,..}=reply else {unreachable!()};
        Self::from_rgba8(*width,*height,bytes.clone())
    }
    pub fn dimensions(&self)->[u32;2]{[self.width,self.height]}
    pub fn pick(&self,x:u32,y:u32,table:&ProducerIdTable)->Result<Option<PickHit>,IdError>{
        let slot=if self.rgba.len()>LOAN_BYTES {
            let Some(w)=windows(self.width,self.height,k::IdpRegion{x,y,w:1,h:1}).next() else {return Ok(None)};
            let at=w.offset as usize*4;
            checked(k::idp_pick(&self.rgba[at..at+4],&table.rows,&table.index,1,1,0,0).unwrap())?
        } else {
            checked(k::idp_pick(&self.rgba,&table.rows,&table.index,self.width,self.height,x,y).unwrap())?
        };
        Ok(slot.checked_sub(1).map(|i|{
            let r=&table.records[i];
            PickHit{id:r.id,owner:r.owner.clone(),producer:r.producer.clone()}
        }))
    }
    fn full(&self)->[u32;4]{[0,0,self.width,self.height]}
    fn scan(&self,t:&ProducerIdTable,bins:&mut [u64],[x,y,w,h]:[u32;4],mask:&[u8])->Result<(),IdError>{
        let area=k::IdpRegion{x,y,w,h};
        if self.rgba.len()>LOAN_BYTES {
            for part in windows(self.width,self.height,area) {
                let at=part.offset as usize*4;
                let end=at+part.count as usize*4;
                let filter=if mask.is_empty(){mask}else{&mask[at..end]};
                let local=k::IdpRegion{x:0,y:0,w:part.count,h:1};
                checked(k::idp_scan_at(&self.rgba[at..end],filter,&t.rows,&t.index,bins,
                    part.count,1,local,part.x,part.y).unwrap())?;
            }
        } else {
            checked(k::idp_scan(&self.rgba,mask,&t.rows,&t.index,bins,self.width,self.height,area).unwrap())?;
        }
        Ok(())
    }
    fn entries(&self,t:&ProducerIdTable,bins:&mut [u64],count:bool)->Vec<(Owner,ExactCoverage)>{
        let n=k::idp_order(&t.rows,&t.keys,bins,count).unwrap();
        bins[1..].chunks_exact(6).take(n as usize).map(|v|{
            let owner=t.records[v[0] as usize].owner.clone();
            (owner,ExactCoverage{visible_pixels:v[1],total_pixels:k::idp_pixels(self.width,self.height).unwrap(),
            bounds:[v[2] as u32,v[3] as u32,v[4] as u32,v[5] as u32]})
        }).collect()
    }
    pub fn pick_region(&self,x:u32,y:u32,w:u32,h:u32,t:&ProducerIdTable)->Result<Vec<(Owner,u64)>,IdError>{
        let mut bins=vec![0;bin_words(t.records.len())?];
        self.scan(t,&mut bins,[x,y,w,h],&[])?;
        Ok(self.entries(t,&mut bins,true).into_iter().map(|(o,v)|(o,v.visible_pixels)).collect())
    }
    pub fn coverage(&self,t:&ProducerIdTable)->Result<Vec<(Owner,ExactCoverage)>,IdError>{
        let mut bins=vec![0;bin_words(t.records.len())?];
        self.scan(t,&mut bins,self.full(),&[])?;
        Ok(self.entries(t,&mut bins,false))
    }
    pub(crate) fn masked(&self,t:&ProducerIdTable,target:OwnerRef<'_>,mask:&Self)->Result<ExactVisibility,IdError>{
        let mut bins=vec![0;bin_words(t.records.len())?];
        self.scan(t,&mut bins,self.full(),&mask.rgba)?;
        Ok(self.visibility(t,target,&mut bins,0,true))
    }
    fn visibility(&self,t:&ProducerIdTable,target:OwnerRef<'_>,bins:&mut [u64],extent:u32,geometry:bool)->ExactVisibility{
        let (kind,a,b,key)=match target {
            OwnerRef::Entity(e)=>(0,e.index,e.generation,&[][..]),
            OwnerRef::Instance{scope,key}=>(1,scope.0,scope.1,key)
        };
        let v=k::idp_resolve(&t.rows,&t.keys,bins,kind,a,b,key,geometry,extent,self.width,self.height).unwrap();
        let mut entries=bins[1..].chunks_exact(6).take(v.count as usize);
        match v.tag {
            0=>ExactVisibility::ZeroExtent,
            1=>ExactVisibility::OffScreen,
            2=>{
                let row=entries.nth(v.hit as usize).unwrap();
                ExactVisibility::Visible{visible_pixels:row[1],total_pixels:v.total,
                    bounds:[row[2] as _,row[3] as _,row[4] as _,row[5] as _],has_translucent_parts:v.translucent!=0}
            }
            3=>ExactVisibility::TranslucentUnattributed,
            4=>ExactVisibility::OccludedBy{occluders:entries.map(|row|
                (t.records[row[0] as usize].owner.clone(),row[1])).collect()},
            _=>unreachable!()
        }
    }
}
pub fn audit_visibility(report:&LookReport,id_buffer:&IdBuffer,table:&ProducerIdTable,target:OwnerRef<'_>)->Result<ExactVisibility,IdError>{
    crate::encoding::value(k::idp_view_error(id_buffer.width,id_buffer.height,report.pixels[0],report.pixels[1]).unwrap(),"",&[])?;
    let mut bins=vec![0;bin_words(table.records.len())?];
    let seen=u32::try_from(report.seen.len()).map_err(|_|IdError::InvalidGeometry("too many seen entries"))?;
    let rejected=u32::try_from(report.rejected.len()).map_err(|_|IdError::InvalidGeometry("too many rejected entries"))?;
    let mut region=[0;4];
    let mut op=k::IdpAudit::default();
    let (mut matched,mut extent)=(false,0);
    loop {
        op=k::idp_audit(op,seen,rejected,matched,extent).unwrap();
        let i=op.index as usize;
        match op.request {
            1=>{
                let rec=&report.seen[i];
                matched=target.matches(&rec.owner);
                let [l,t,r,b]=rec.placed.rect;
                extent=k::idp_rect(l,t,r,b,id_buffer.width,id_buffer.height,&mut region).unwrap();
            }
            2=>id_buffer.scan(table,&mut bins,region,&[])?,
            3=>matched=target.matches(&report.rejected[i].owner),
            4=>return Ok(id_buffer.visibility(table,target,&mut bins,op.extent,false)),
            5=>{
                let rec=&report.rejected[i];
                return Ok(ExactVisibility::RejectedByProducer{producer:rec.producer.to_string(),reason:rec.reason.to_string()})
            }
            6=>return Ok(ExactVisibility::AbsentFromReport),
            _=>unreachable!()
        }
    }
}
