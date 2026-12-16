
// Only external function pointers are kept outside the numeric and byte stores.
type Predicate=fn(&exact_game_core::Read<'_>)->ConditionValue;
#[derive(Default)]
pub(crate) struct Lines {
    state:[u32;4],
    rows:Vec<u32>,
    payload:[Vec<(scenario_k::ScAuthored,Vec<u8>)>;2],
    checks:Vec<Predicate>,
}
impl Lines {
    fn register(&mut self,c:&Condition)->u64{
        let at=self.checks.len();
        self.checks.push(c.check);
        at as u64
    }
    fn push(&mut self,line:Line){
        use Step::*;
        let p=|p:Player|p.0 as u64;
        let f=|x:f32|x.to_bits() as u64;
        let mut key="";
        let mut blob=Vec::new();
        let range=|r:&JournalRange|match r{JournalRange::SinceLastStep=>(0,0),JournalRange::SinceTicks(t)=>(1,*t)};
        let (tag,v)=match &line{
            Line::Step(step)=>(step_tag(step),match step{
                Press{player,action}|Release{player,action}=>{key=action;vec![p(*player)]}
                Hold{player,action,ticks}=>{key=action;vec![p(*player),*ticks]}
                Pointer{player,view,phase,point}=>vec![p(*player),*view as u64,*phase as u64,f(point[0]),f(point[1])],
                Message{player,topic,payload}=>{key=topic;blob=payload.clone();vec![p(*player)]}
                Axis{player,name,value}=>{key=name;vec![p(*player),f(value[0]),f(value[1])]}
                Advance(t)|CheckpointRestore{ticks:t}=>vec![*t],
                Wait{condition,at_most}=>{key=condition.name();vec![self.register(condition),*at_most]}
                Rollback{ticks,inputs}=>{
                    for input in inputs{
                        let bytes=data::encode(&InputEvent{at:Tick(input.after),player:input.player,kind:input.kind.clone()});
                        blob.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
                        blob.extend(bytes);
                    }
                    vec![*ticks,inputs.len() as u64]
                }
                SaveLoad|RecordReplay=>vec![]
            }),
            Line::Expect(e)=>match e{
                Expect::World(c)=>{key=c.name();(12,vec![self.register(c)])}
                Expect::Cue{kind,source,count,range:r}=>{
                    key=kind;let(a,b)=range(r);
                    match source{Some(e)=>(18,vec![*count as u64,a,b,e.index as u64,e.generation as u64]),None=>(13,vec![*count as u64,a,b])}
                }
                Expect::Message{topic,count,range:r}=>{key=topic;let(a,b)=range(r);(14,vec![*count as u64,a,b])}
                Expect::Look(l)=>{
                    let (tag,a,b)=match &l.target{
                        LookTarget::Entity(e)=>(0,e.index,e.generation),
                        LookTarget::Instance{scope,key}=>{blob=key.clone();(1,scope.0,scope.1)}
                    };
                    let xy=l.at_least_points.unwrap_or_default();
                    (15,vec![tag,a as u64,b as u64,l.view as u64,l.inside_view as u64,l.inside_safe_area as u64,
                        l.at_least_points.is_some() as u64,f(xy[0])|(f(xy[1])<<32)])
                }
                Expect::Budget(b)=>(16,vec![b.kind as u64,b.at_most]),
                Expect::Pin(pin)=>{
                    blob=pin.state.clone().unwrap_or_default();
                    (17,vec![pin.world.is_some() as u64+2*pin.emitted.is_some() as u64+4*pin.state.is_some() as u64,
                        pin.world.unwrap_or(0),pin.emitted.unwrap_or(0)])
                }
            }
        };
        let mut row=[scenario_k::ScAuthored::default()];
        let mut bytes=Vec::new();
        let size=scenario_k::sc_payload(tag,&v,key.as_bytes(),&blob,&mut row,&mut bytes).unwrap();
        assert_ne!(size,u32::MAX);
        if size!=0{
            bytes.resize(size as usize,0);
            assert_eq!(scenario_k::sc_payload(tag,&v,key.as_bytes(),&blob,&mut row,&mut bytes).unwrap(),size);
        }
        let at=self.state[0];
        self.rows.resize(2*(at as usize+1),0);
        let index=scenario_k::sc_add_line(&mut self.state,&mut self.rows,tag).unwrap();
        let mut slot=[0;2];
        assert!(scenario_k::sc_line_at(&self.state,&self.rows,at,&mut slot).unwrap());
        let store=&mut self.payload[slot[0] as usize];
        assert_eq!(index as usize,store.len());
        store.push((row[0],bytes));
    }
    pub(crate) fn project(&self)->Vec<Line>{
        (0..self.state[0]).map(|at|self.get(at)).collect()
    }
    fn preflight(&self,at:u32)->(u32,[u64;5],&str){
        let mut slot=[0;2];
        assert!(scenario_k::sc_line_at(&self.state,&self.rows,at,&mut slot).unwrap());
        let (row,bytes)=&self.payload[slot[0] as usize][slot[1] as usize];
        let mut fields=[0;5];
        let tag=scenario_k::sc_preflight(std::slice::from_ref(row),&mut fields).unwrap();
        assert_ne!(tag,u32::MAX);
        (tag,fields,std::str::from_utf8(&bytes[..row.key_end as usize]).unwrap())
    }
    fn get(&self,at:u32)->Line{
        use Step::*;
        let mut slot=[0;2];
        assert!(scenario_k::sc_line_at(&self.state,&self.rows,at,&mut slot).unwrap());
        let (row,bytes)=&self.payload[slot[0] as usize][slot[1] as usize];
        let a=row.args;
        let v=[a.a,a.b,a.c,a.d,a.e,a.f,a.g,a.h];
        let key=std::str::from_utf8(&bytes[..row.key_end as usize]).unwrap().to_owned();
        let blob=&bytes[row.key_end as usize..row.blob_end as usize];
        let player=Player(v[0] as _);
        let f=|n:u64|f32::from_bits(n as u32);
        let range=if v[1]==0{JournalRange::SinceLastStep}else{JournalRange::SinceTicks(v[2])};
        let condition=||Condition::new(key.clone(),self.checks[v[0] as usize]);
        Line::Step(match row.tag{
            0=>Press{player,action:key},1=>Release{player,action:key},2=>Hold{player,action:key,ticks:v[1]},
            3=>Pointer{player,view:v[1] as u32,phase:[PointerPhase::Down,PointerPhase::Move,PointerPhase::Up,PointerPhase::Cancel][v[2] as usize],point:[f(v[3]),f(v[4])]},
            4=>Message{player,topic:key,payload:blob.to_vec()},
            5=>Axis{player,name:key,value:[f(v[1]),f(v[2])]},
            6=>Advance(v[0]),7=>Wait{condition:condition(),at_most:v[1]},8=>CheckpointRestore{ticks:v[0]},
            9=>{
                let mut src=blob;
                let inputs=(0..v[1]).map(|_|{
                    let size=u32::from_le_bytes(src[..4].try_into().unwrap()) as usize;
                    let event:InputEvent=data::decode(&src[4..4+size]).unwrap();
                    src=&src[4+size..];
                    RollbackInput::new(event.at.0,event.player,event.kind)
                }).collect();
                Rollback{ticks:v[0],inputs}
            }
            10=>SaveLoad,11=>RecordReplay,
            tag=>return Line::Expect(match tag{
                12=>Expect::World(condition()),
                13|18=>Expect::Cue{kind:key,source:(tag==18).then_some(Entity{index:v[3] as _,generation:v[4] as _}),count:usize::try_from(v[0]).expect("count exceeds usize"),range},
                14=>Expect::Message{topic:key,count:usize::try_from(v[0]).expect("count exceeds usize"),range},
                15=>Expect::Look(Look{target:if v[0]==0{LookTarget::Entity(Entity{index:v[1] as _,generation:v[2] as _})}
                    else{LookTarget::instance((v[1] as _,v[2] as _),blob)},view:v[3] as _,inside_view:v[4]!=0,inside_safe_area:v[5]!=0,
                    at_least_points:(v[6]!=0).then_some([f(v[7]),f(v[7]>>32)])}),
                16=>Expect::Budget(Budget{kind:[BudgetKind::RowsWritten,BudgetKind::RowsPropagated,BudgetKind::PagesCopied,BudgetKind::BytesUploaded][v[0] as usize],at_most:v[1]}),
                17=>Expect::Pin(Pin{world:(v[0]&1!=0).then_some(v[1]),emitted:(v[0]&2!=0).then_some(v[2]),state:(v[0]&4!=0).then(||blob.to_vec())}),
                _=>unreachable!()
            })
        })
    }
}
