struct Styles(u64);
impl Styles { fn values(&self)->Option<u64> { Some(self.0) } }
struct Links { theme:u64 }
impl Links { fn selected_columns<const SELECT:u32>(&self)->u32 { SELECT } }
struct Mounted { names:() }
struct State { theme:u64 }
type Update=(u64,u64,Option<u64>);
struct Session { core:Turn, plan:u64, styles:Option<Styles>, state:Option<State>, mounted:Mounted }

pub struct Turn { log:Vec<u64>, refuse:u64 }
impl Turn {
    fn turn(&mut self, f:impl FnOnce(&mut Turn)->Result<(),u64>)->Result<(),u64>{
        f(self)?;
        if self.refuse==9 {return Err(9);}
        Ok(())
    }
    fn with_baked_styles(&mut self,table:Option<u64>,f:impl FnOnce(&mut Turn)->Result<(),u64>)->Result<(),u64>{
        self.log.push(table.unwrap_or(0));
        f(self)
    }
    fn set_style_value(&mut self,slot:u64,prop:u64,val:Option<u64>)->Result<(),u64>{
        self.log.push(slot*100+prop*10+val.unwrap_or(0));
        if slot==self.refuse {Err(slot)}else{Ok(())}
    }
}
pub mod field {
    pub fn publish<const SELECT:u32>(_:u32,field:u64,turn:&mut super::Turn,_:&mut (),
                 slot:u64,value:Option<&u64>,_:Option<()>)->Result<(),u64>{
        turn.set_style_value(slot,field,value.copied())
    }
}
include!("original_design_turn.rs");

pub fn cases() {
    for flags in 0u64..12 {
        let label=format!("design_turn_{flags}");
        for n in 0u64..=2 {
            for m in 0u64..=2 {
                for refuse in [0,1,2,3,4,9] {
                    let mut session=Session {
                        plan:1,core:Turn{log:vec![],refuse},mounted:Mounted{names:()},
                        styles:(flags&1!=0).then_some(Styles(5)),
                        state:(flags&2!=0).then_some(State{theme:7}),
                    };
                    let next=match flags>>2{0=>None,1=>Some(None),_=>Some(Some(Styles(6)))};
                    let updates=(1..=n).map(|id|(id,1,(id==1).then_some(3))).collect();
                    let dynamic=(3..3+m).map(|id|(id,2,(id==3).then_some(4))).collect();
                    let result=session.apply::<32>(next,2,Links{theme:8},updates,dynamic);
                    if let Err(message)=&result{
                        assert_eq!(message,&format!("replace_design_plan refused: {refuse}"));
                    }
                    let mut answer=vec![u64::from(result.is_err()),session.plan,
                        session.styles.map_or(0,|s|s.0),session.state.map_or(0,|s|s.theme),
                        session.core.log.len() as u64];
                    answer.extend(session.core.log);
                    super::record(&label,194,"",&[],&[flags,n,m,refuse],0,&answer);
                }
            }
        }
    }
}
