#[cfg(test)]
let individual=self.defect==crate::checks::Defect::PerKeyBlock;
#[cfg(not(test))]
let individual=false;
let mut state=[0;5];
let mut answers=Vec::new();
let mut requests=Vec::new();
let mut memory:Option<Option<&[u8]>>=None;
let count=keys.len().try_into().unwrap();
let runs=self.runs.len() as u32;
loop {
    let op=k::sw_reads(&mut state,count,runs,individual,memory.is_some(),memory.flatten().is_some()).unwrap();
    let position=state[1] as usize;
    match op {
        0=>return Ok(answers),
        1=>{
            let key=keys[position];
            read_key(k::sw_read_validate(key).unwrap(),key)?;
        }
        2=>{
            answers.resize(state[2] as usize,None);
            requests=Vec::with_capacity(state[3] as usize);
        }
        3=>memory=self.memory_row(keys[position]),
        4=>answers[position]=Some(memory.flatten().unwrap().to_vec()),
        5=>requests.push((keys[position],position)),
        6=>sort(&mut requests),
        7=>self.run_points(&mut requests,&mut answers)?,
        8=>return keys.iter().map(|key|self.get_row(key)).collect(),
        _=>unreachable!(),
    }
}
