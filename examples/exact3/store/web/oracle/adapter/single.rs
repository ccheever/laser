#[cfg(test)]
let extra=self.defect==crate::checks::Defect::ExtraPointBlock;
#[cfg(not(test))]
let extra=false;
let memory=self.memory_row(key);
match k::sw_single(memory.is_some(),memory.flatten().is_some(),extra).unwrap(){
    0=>Ok(None),
    1=>Ok(Some(memory.flatten().unwrap().to_vec())),
    rounds @ 2..=3=>{
        let mut answer=[None];
        self.run_points(&mut [(key,0)],&mut answer)?;
        if rounds==3 {self.run_points(&mut [(key,0)],&mut [None])?;}
        let [answer]=answer;
        Ok(answer)
    }
    _=>unreachable!(),
}
