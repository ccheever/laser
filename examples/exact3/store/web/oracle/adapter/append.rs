let live=self.live();
let files=self.files.get_mut();
#[cfg(feature="observe")]
let log=observe::write::span(observe::write::Cause::Log,0);
let number=k::sw_next_commit(self.log.number).unwrap();
if number==0 {return Err(Refusal::Full)}
let (bytes,crc,record)=log::encode(batch,&self.log,number);
let mut candidate=[self.log.end,self.log.record_bytes,self.log.number,self.log.through,self.log.previous as u64,self.written.0,self.shared];
let strict=durability==Durability::Strict;
#[cfg(test)]
let early=self.defect==checks::Defect::EarlyAck;
#[cfg(not(test))]
let early=false;
let entries=batch.entries().count() as u64;
let length=bytes.len() as u64;
let mut encoded=Some(bytes);
let mut phase=0;
loop{
    phase=k::sw_append(&mut candidate,phase,length,record,crc as u64,entries,self.options.replay_bytes,self.options.replay_entries,strict,early).unwrap();
    match phase{
        0=>return Err(Refusal::Full),
        1=>{
            #[cfg(test)]
            if self.defect==checks::Defect::ApplyBeforeWrite{
                for (key,value) in batch.entries(){self.rows.apply(key,value);}
            }
            let bytes=encoded.take().unwrap();
            write_span!(Write,bytes.len(),files.write(live,self.log.end,&bytes)).map_err(append_error)?;
        }
        2=>write_span!(Sync,0,files.flush(live)).map_err(append_error)?,
        3=>break,
        _=>unreachable!()
    }
}
#[cfg(feature="observe")]
log.bytes(record);
self.log=log::Log{end:candidate[0],record_bytes:candidate[1],number:candidate[2],through:candidate[3],previous:candidate[4] as u32};
self.written.0=candidate[5];
self.shared=candidate[6];
#[cfg(feature="observe")]
let _span=observe::write::span(observe::write::Cause::Rows,record);
for (key,value) in batch.entries(){
    #[cfg(test)]
    if self.defect==checks::Defect::ReplayPerEntry {std::hint::black_box(key.to_vec());}
    self.rows.apply(key,value);
}
Ok(())
