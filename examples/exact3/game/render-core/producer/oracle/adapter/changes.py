"""Hold the Rust borrows exactly as long as the consumer uses them."""
def install(s):
    start=s.index('        if self.gone {')
    end=s.index('\n    }',start)
    s=s[:start]+'''        let mut own=None;
        let mut world=None;
        let mut read=false;
        let mut observed=false;
        loop {
            match k::rc_changes_restart(self.gone,read,self.restart.world.is_some(),observed,world.is_some()).unwrap() {
                0=>return own,
                1=>return Some(exact_game_core::Restart::AnotherHistory),
                2=>{own=self.looks.restart(self.restart.since); read=true;},
                3=>{world=self.restart.world.unwrap().read(); observed=true;},
                4=>return world,
                _=>unreachable!()
            }
        }'''+s[end:]
    start=s.index('        let rows = self.rows.iter().filter(')
    end=s.index('\n    }',start)
    s=s[:start]+'''        self.rows.iter().filter_map(move |row| {
            let (owner,look)=row.key();
            let action=k::rc_changes_of(look,L::ID,self.gone).unwrap();
            if action==0 {return None;}
            let value=row.value::<L>(self.looks,self.search);
            Some((owner,value.filter(|_| action==1)))
        })'''+s[end:]
    s=s.replace('if self.gone {\n            return None;', '''if !k::rc_ordered_change_pair(self.gone,matches!(self.row,LookRow::Known(..))).unwrap(){
            return None;''')
    s=s.replace('LookRow::Known(..) => None,','LookRow::Known(..) => unreachable!(),')
    s=s.replace('if len == 0 || self.payload == 0 {','if !k::rc_records_payloads(len,self.payload as u64).unwrap() {')
    s=s.replace('if len == 0 {','if !k::rc_records_poses(len).unwrap() {')
    for kind,key in [('payload','payload.index'),('poses','range.first')]:
        old=f'''match named {{
            Some(named) => named,
            None => crate::refusal::unheld_{kind}(self.producer, {key}),
        }}'''
        assert old in s
        s=s.replace(old,f'''if k::rc_records_release(named.is_some(),named.unwrap_or_default(),false).unwrap()==1 {{
            crate::refusal::unheld_{kind}(self.producer,{key})
        }}
        named.unwrap()''')
    return s.replace('if named != 0 {','if k::rc_records_release(true,named,true).unwrap()==2 {')
