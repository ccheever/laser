        let mut st=[0;2];
        let mut response=None::<ConditionValue>;
        let mut bytes=vec![];
        loop{
            let holds=response.as_ref().is_some_and(|r|r.holds);
            let seen=response.as_ref().map_or("",|r|r.seen.as_str());
            match scenario_k::sc_condition(&mut st,holds,seen.as_bytes(),&mut bytes).unwrap(){
                1=>response=Some((self.check)(world)),
                2=>bytes.resize(st[1] as usize,0),
                status @ (3|4)=>return ConditionValue::new(status==4,String::from_utf8(bytes).unwrap()),
                _=>unreachable!()
            }
        }
