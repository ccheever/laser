use laser_k as k;
fn checked(result:u64)->Result<usize,IdError>{
    let v=result as u32;
    match result>>32 {
        0=>Ok(v as usize),
        3=>Err(IdError::CorruptBackgroundAlpha),
        4=>Err(IdError::CorruptAlpha{id:v&0xffffff,alpha:(v>>24) as u8}),
        5=>Err(IdError::WhiteSentinel),
        7=>Err(IdError::UnregisteredId(v)),
        8=>Err(IdError::TranslucentAttributed{id:v}),
        _=>unreachable!()
    }
}
fn size(width:u32,height:u32,stride:Option<usize>,actual:usize)->Result<usize,IdError>{
    let bytes_per_row=stride.unwrap_or(0);
    let r=k::idp_size(width,height,bytes_per_row as u64,actual as u64,usize::MAX as u64,stride.is_some()).unwrap();
    let expected=r.expected as usize;
    match r.status {
        0=>Ok(r.packed as usize),
        1=>Err(IdError::InvalidDimensions{width,height}),
        2=>Err(IdError::StrideTooSmall{bytes_per_row,min_row:expected}),
        3=>Err(IdError::ByteLengthMismatch{expected,actual}),
        _=>unreachable!()
    }
}
impl IdBuffer {
    pub fn from_rgba8(width:u32,height:u32,rgba:Vec<u8>)->Result<Self,IdError>{
        size(width,height,None,rgba.len())?;
        Ok(Self{width,height,rgba})
    }
    pub fn from_strided(width:u32,height:u32,bytes_per_row:usize,raw:&[u8])->Result<Self,IdError>{
        let mut rgba=vec![0;size(width,height,Some(bytes_per_row),raw.len())?];
        k::idp_unpack(raw,&mut rgba,bytes_per_row.try_into().unwrap(),width).unwrap();
        Ok(Self{width,height,rgba})
    }
    pub fn from_readback(reply:&ReplyBody)->Result<Self,IdError>{
        let status=k::idp_readback(matches!(reply,ReplyBody::Readback{..}),
            matches!(reply,ReplyBody::Readback{format:Format::Rgba8Unorm,..})).unwrap();
        match reply {
            ReplyBody::Readback{width,height,format,bytes,..} if status==0=>Self::from_rgba8(*width,*height,bytes.clone()),
            ReplyBody::Readback{format,..}=>Err(IdError::WrongFormat(*format)),
            _=>Err(IdError::InvalidDimensions{width:0,height:0})
        }
    }
    pub fn dimensions(&self)->[u32;2]{[self.width,self.height]}
    pub fn pick(&self,x:u32,y:u32,table:&ProducerIdTable)->Result<Option<PickHit>,IdError>{
        let slot=checked(k::idp_pick(&self.rgba,&table.rows,self.width,self.height,x,y).unwrap())?;
        Ok(slot.checked_sub(1).map(|i|{
            let r=&table.records[i];
            PickHit{id:r.id,owner:r.owner.clone(),producer:r.producer.clone()}
        }))
    }
    fn full(&self)->[u32;4]{[0,0,self.width,self.height]}
    fn scan(&self,t:&ProducerIdTable,bins:&mut [u64],[x,y,w,h]:[u32;4],mask:&[u8])->Result<(),IdError>{
        checked(k::idp_scan(&self.rgba,&t.keys,mask,&t.rows,bins,self.width,self.height,k::IdpRegion{x,y,w,h}).unwrap())?;
        Ok(())
    }
    fn entries(&self,t:&ProducerIdTable,bins:&mut [u64],count:bool)->Vec<(Owner,ExactCoverage)>{
        let n=k::idp_order(&t.rows,&t.keys,bins,count).unwrap();
        bins[1..].chunks_exact(6).take(n as usize).map(|v|{
            let owner=t.records[v[0] as usize].owner.clone();
            (owner,ExactCoverage{visible_pixels:v[1],total_pixels:self.width as u64*self.height as u64,
            bounds:[v[2] as u32,v[3] as u32,v[4] as u32,v[5] as u32]})
        }).collect()
    }
    pub fn pick_region(&self,x:u32,y:u32,w:u32,h:u32,t:&ProducerIdTable)->Result<Vec<(Owner,u64)>,IdError>{
        let mut bins=vec![0;1+6*t.records.len()];
        self.scan(t,&mut bins,[x,y,w,h],&[])?;
        Ok(self.entries(t,&mut bins,true).into_iter().map(|(o,v)|(o,v.visible_pixels)).collect())
    }
    pub fn coverage(&self,t:&ProducerIdTable)->Result<Vec<(Owner,ExactCoverage)>,IdError>{
        let mut bins=vec![0;1+6*t.records.len()];
        self.scan(t,&mut bins,self.full(),&[])?;
        Ok(self.entries(t,&mut bins,false))
    }
    pub(crate) fn masked(&self,t:&ProducerIdTable,target:OwnerRef<'_>,mask:&Self)->Result<ExactVisibility,IdError>{
        let mut bins=vec![0;1+6*t.records.len()];
        self.scan(t,&mut bins,self.full(),&mask.rgba)?;
        let extent=if bins[0]==0 {1} else {2}; Ok(self.visibility(t,target,&mut bins,extent,true))
    }
    fn visibility(&self,t:&ProducerIdTable,target:OwnerRef<'_>,bins:&mut [u64],extent:u32,geometry:bool)->ExactVisibility{
        let all=self.entries(t,bins,true);
        let hit=all.iter().find(|(owner,_)|target.matches(owner));
        let translucent=!geometry && t.has_translucent(|o|target.matches(o));
        match k::idp_visibility(extent,hit.is_some(),translucent,!all.is_empty()).unwrap(){
            0=>ExactVisibility::ZeroExtent,
            1=>ExactVisibility::OffScreen,
            2=>{
                let v=hit.unwrap().1;
                ExactVisibility::Visible{visible_pixels:v.visible_pixels,total_pixels:if geometry{bins[0]}else{v.total_pixels},bounds:v.bounds,has_translucent_parts:translucent}
            }
            3=>ExactVisibility::TranslucentUnattributed,
            _=>ExactVisibility::OccludedBy{occluders:all.into_iter().map(|(o,v)|(o,v.visible_pixels)).collect()}
        }
    }
}
pub fn audit_visibility(report:&LookReport,id_buffer:&IdBuffer,table:&ProducerIdTable,target:OwnerRef<'_>)->Result<ExactVisibility,IdError>{
    if !k::idp_viewport(id_buffer.width,id_buffer.height,report.pixels[0],report.pixels[1]).unwrap(){return Err(IdError::ViewportMismatch{buffer:id_buffer.dimensions(),report:report.pixels})}
    let mut bins=vec![0;1+6*table.records.len()];
    let mut extent=None;
    for rec in report.seen.iter().filter(|r|target.matches(&r.owner)){
        let [l,t,r,b]=rec.placed.rect;
        let mut region=[0;4];
        let status=k::idp_rect(l,t,r,b,id_buffer.width,id_buffer.height,&mut region).unwrap();
        extent=Some(status.max(extent.unwrap_or(0)));
        if status==2 {id_buffer.scan(table,&mut bins,region,&[])?;}
    }
    if let Some(e)=extent {return Ok(id_buffer.visibility(table,target,&mut bins,e,false));}
    Ok(match report.rejected.iter().find(|r|target.matches(&r.owner)){
        Some(v)=>ExactVisibility::RejectedByProducer{producer:v.producer.to_string(),reason:v.reason.to_string()},
        None=>ExactVisibility::AbsentFromReport
    })
}
