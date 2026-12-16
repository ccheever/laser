use super::{ffi, Text};

fn diagnostic(code: u32, path: &str) -> String {
    let mut dst = vec![0; 64 + path.len()];
    let n = ffi::lo_receipts_diagnostic(code, path.as_bytes(), &mut dst).unwrap();
    assert!(n <= dst.len() as u64);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}

fn project(diff: &str, log: &str, words: &mut Vec<u64>) -> Result<(), String> {
    loop {
        let n = ffi::lo_receipts_history(diff.as_bytes(), log.as_bytes(), words).unwrap();
        if n == (1 << 63) + 3 {
            let size = (words.len()*2).clamp(7,u32::MAX as usize);
            assert!(size > words.len());
            words.resize(size,0);
            continue;
        }
        if n >> 63 != 0 { return Err(diagnostic(n as u32, "")); }
        words.truncate(n as usize * 7);
        return Ok(());
    }
}

impl History {
    pub(crate) fn load(
        root: &Path,
        (qualification, base, tree): (&Qualification, &str, &str),
        inputs: &mut Inputs,
        work: &Work,
        diagnostics: &mut Vec<String>,
    ) -> Result<Self, String> {
        let deadline = Instant::now() + Duration::from_secs(1);
        let mut text=Text::default();
        let mut input:Vec<u8>=text.words([qualification.tree.as_str(),tree,&qualification.base,base])
            .into_iter().flat_map(u64::to_le_bytes).collect();
        input.extend(text.0);
        let mut state=[0;17];
        let mut bytes=vec![];
        let mut reply=[0;6];
        let mut action=0;
        let mut rows=Vec::new();
        let mut results=[String::new(),String::new()];
        let mut first=None;
        loop {
            let op=ffi::lo_receipts_step(action,4,&input,&mut state,&mut bytes,&reply).unwrap();
            action=1;
            reply=[state[1],0,0,state[2],state[3],0];
            match op {
                0 => break,
                1 => bytes.resize(state[6] as usize,0),
                20 => {
                    let args:Vec<_>=std::str::from_utf8(&bytes[..state[8] as usize]).unwrap().split_terminator('\0').collect();
                    let index=state[4] as usize;
                    work.add(|c| c.main_history_calls+=1);
                    let r=work.capture(root,&args,&[],Some(deadline)).and_then(|output|{
                        results[index]=output;
                        project(&results[0],&results[1],&mut rows)
                    });
                    if let Err(e)=r {
                        reply[2]=1;
                        first=Some(e);
                    }
                }
                _ => unreachable!(),
            }
        }
        if let Some(e)=first {return Err(e);}
        assert_eq!(state[11],0);
        let [diff, log]=results.map(|s|Text(s.into_bytes()));
        let field=|word| if word==u64::MAX { "absent".to_owned() } else { diff.get(word).to_owned() };
        let mut order=vec![None;rows.len()/7];
        for row in rows.chunks_exact(7) {
            if row[6]>0 {order[row[6] as usize-1]=Some(row);}
        }
        for row in order.into_iter().flatten() {
            inputs.load_control(root,diff.get(row[0]),&field(row[1]),deadline,work)?;
        }
        let mut changes=Vec::new();
        for row in rows.chunks_exact(7) {
            let path=diff.get(row[0]);
            if row[5]==u64::MAX {
                diagnostics.push(diagnostic(0,path));
            } else {
                changes.push(Change{
                    cause:Cause{path:path.into(),commit:log.get(row[5]).into()},
                    old:[field(row[1]),field(row[2])],
                    new:[field(row[3]),field(row[4])],
                });
            }
        }
        Ok(Self(changes))
    }

    pub(crate) fn causes(&self, inputs: &Inputs, units: &Units, unit: &Unit,
        prose: &impl Fn(&str) -> bool, work: &Work) -> Vec<Cause> {
        let mut text=Text::default();
        let mut words=Vec::new();
        for change in &self.0 {
            for entry in [&change.old, &change.new] {
                words.push(text.optional(inputs.reading(units, unit, &change.cause.path, entry, prose)));
            }
        }
        let mut indices=vec![0;self.0.len()];
        let mut charge=[0];
        let n=ffi::lo_receipts_causes(&words,&text.0,&mut indices,&mut charge).unwrap();
        work.add(|c|c.changed_input_projections+=charge[0]);
        indices[..n as usize].iter().map(|&i|self.0[i as usize].cause.clone()).collect()
    }
}
