        let mut times = [0.0;2];
        for (i,temp) in ["warm","cold"].iter().enumerate() {
            match simulate(&self.jobs,&self.durations(i==1),early,work,|_|{}) {
                Ok(time)=>times[i]=time,
                Err(reason)=>return Some(format!("[{section}] {temp} replay: {reason}")),
            }
        }
        let mut addition=[0];
        let code=super::abi::lo_replay_overrun(times[0].to_bits(),times[1].to_bits(),limit as u64,&mut addition).unwrap();
        if code==0 { return None; }
        let i=code as usize-1;
        let (temperature,reading,growth)=(["warm","cold"][i],times[i],addition[0]);
        Some(format!(
            "[{section}] {temperature} replay reads {reading:.3} s above the {limit} s ceiling; append [{growth}, \"Name the rows that extend the critical path\"] to [{section}].grow"
        ))
    }
}
