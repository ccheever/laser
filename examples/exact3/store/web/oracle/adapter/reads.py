from pathlib import Path


def change_reads(src,forward):
    path=src/"reads.rs"
    text=path.read_text()
    text=forward(text,{
        "get_row":Path(__file__).with_name("single.rs").read_text(),
        "get_rows":Path(__file__).with_name("requests.rs").read_text(),
        "read_checksum_bytes":"k::sw_read_table_bytes(self.options.index_cache_bytes as u64).unwrap() as usize",
        "read_checksums":"""#[cfg(test)]
            let scalar=self.defect==crate::checks::Defect::ReadByteAtATime;
            #[cfg(not(test))]
            let scalar=false;
            k::sw_read_tables(self.options.index_cache_bytes as u64,self.runs.len() as u32,scalar).unwrap()
                .then(||self.read_checksums.get_or_init(||Rc::new(Wide::for_reads())).clone())""",
        "memory_row":"""#[cfg(test)]
            let skip=self.defect==crate::checks::Defect::SkipFrozen;
            #[cfg(not(test))]
            let skip=false;
            let mut phase=0;
            let mut found=None;
            loop {
                phase=k::sw_read_memory(phase,found.is_some(),skip).unwrap();
                found=match phase{
                    0=>return None,
                    1=>self.rows.get(key),
                    2=>self.frozen.get(key),
                    3=>return found,
                    _=>unreachable!()
                }
            }""",
        "run_points":"""if requests.is_empty(){return Ok(())}
            let wide=self.read_checksums();
            let mut state=[0;6];
            let mut held=false;
            loop {
                match k::sw_gather(&mut state,self.runs.len() as u32,requests.len() as u32,held).unwrap(){
                    0=>return Ok(()),
                    1=>{
                        let run=&self.runs[state[1] as usize];
                        #[cfg(feature="observe")]
                        crate::observe::run();
                        let mut files=self.files.try_borrow_mut().map_err(|_|Refusal::Busy)?;
                        run.points(&mut *files,&mut requests[..state[5] as usize],answers,wide.clone(),
                            #[cfg(unix)] crate::run::read_with!(run,read_points,self.defect),
                            #[cfg(test)] self.defect)?;
                    }
                    2=>held=requests[state[3] as usize].1==HELD,
                    3=>requests[state[2] as usize-1]=requests[state[4] as usize],
                    _=>unreachable!()
                }
            }""",
        "sort":"""let mut state=[0;6];
            let mut order=0;
            loop{
                match k::sw_heap(&mut state,heap.len() as u32,order).unwrap(){
                    0=>return,
                    1=>order=heap[state[4] as usize].cmp(&heap[state[5] as usize]) as i32,
                    2=>heap.swap(state[4] as usize,state[5] as usize),
                    _=>unreachable!()
                }
            }""",
        "scan":Path(__file__).with_name("scan.rs").read_text()
    })
    text=text[:text.index("#[cfg(not(test))]\nmacro_rules! compare_keys")]
    text=text.replace("validate_key(key)?;","read_key(k::sw_read_validate(key).unwrap(),key)?;")
    path.write_text(text+"""
use crate::k;

fn read_key(status:u32,key:&[u8])->Result<(),Refusal>{
    match status {
        0=>Ok(()),
        1=>Err(Refusal::KeyOutOfBounds{bytes:key.len()}),
        2=>Err(Refusal::ReservedKey),
        _=>unreachable!()
    }
}

fn bound_arg(bound:std::ops::Bound<&[u8]>)->(u32,&[u8]){
    use std::ops::Bound::*;
    match bound{Unbounded=>(0,&[]),Included(k)=>(1,k),Excluded(k)=>(2,k)}
}
""")
