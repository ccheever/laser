
// Lending shell. Only K publishes rows and chooses their payload indices.
#[derive(Default)]
pub(crate) struct Lines {
    state:[u32;4],
    rows:Vec<u32>,
    payload:[Vec<Line>;2],
}
impl Lines {
    fn push(&mut self,line:Line){
        let tag=match &line{
            Line::Step(step)=>step_tag(step),
            Line::Expect(e)=>match e{
                Expect::World(_)=>12,Expect::Cue{source:None,..}=>13,Expect::Cue{..}=>18,
                Expect::Message{..}=>14,Expect::Look(_)=>15,Expect::Budget(_)=>16,Expect::Pin(_)=>17
            }
        };
        let at=self.state[0];
        self.rows.resize(2*(at as usize+1),0);
        let index=scenario_k::sc_add_line(&mut self.state,&mut self.rows,tag).unwrap();
        let mut key=[0;2];
        assert!(scenario_k::sc_line_at(&self.state,&self.rows,at,&mut key).unwrap());
        let store=&mut self.payload[key[0] as usize];
        assert_eq!(index as usize,store.len());
        store.push(line);
    }
    pub(crate) fn iter(&self)->impl Iterator<Item=&Line>{
        (0..self.state[0]).map(|at|{
            let mut key=[0;2];
            assert!(scenario_k::sc_line_at(&self.state,&self.rows,at,&mut key).unwrap());
            &self.payload[key[0] as usize][key[1] as usize]
        })
    }
}
