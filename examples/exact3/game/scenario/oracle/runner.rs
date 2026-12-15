use super::*;
use exact_game_core::{Game,Identity,Input,InputKind,Player,Registration,World,PointerPhase,Read};
struct GameClock;
impl Game for GameClock {
    type Args=();
    fn registration()->Registration { Registration::new() }
    fn setup(_: &mut World,_:&()) {}
    fn tick(_: &mut World,_:&Input,_:&()) {}
}
fn new()->Scenario {
    let s=Start::new(&(),5,Identity::default())
        .view(ViewStart::new(3,320.,240.,1.))
        .player(PlayerStart::new(Player(0),&["a","b"]));
    Scenario::new("oracle",s)
}
fn check(read:&Read)->ConditionValue {
    ConditionValue::new(read.tick().0==2,"observed")
}
fn pair([x,y]: [f32;2])->String {format!("{x},{y}")}
include!("adapter/steps.rs");
include!("adapter/parts.rs");
include!("caption.rs");

fn plan(tag:u8,ticks:u64) {
    let p=Player(0);
    let mut offsets=vec![];
    let step=match tag {
        0=>Step::press(p,"a"),1=>Step::release(p,"a"),2=>Step::hold(p,"b",ticks),
        3=>Step::pointer(p,3,PointerPhase::Down,[1.5,2.25]),
        4=>Step::message(p,"greet",vec![0,255]),5=>Step::axis(p,"move",[0.5,-0.25]),
        6=>Step::advance(ticks),7=>Step::wait(Condition::new("tick two",check),ticks),
        8=>Step::checkpoint_restore(ticks),
        9=>{
            offsets=vec![0,1,1,3];
            Step::rollback_with(ticks,offsets.iter().map(|&t|RollbackInput::new(t,p,InputKind::Pressed("b".into()))).collect())
        }
        10=>Step::save_load(),11=>Step::record_replay(),_=>unreachable!()
    };
    caption(Line::Step(step.clone()));
    let mut data=vec![tag];
    data.extend(ticks.to_le_bytes());
    data.push(u8::try_from(offsets.len()).expect("length exceeds field width"));
    for t in offsets {data.extend(t.to_le_bytes());}
    let d=new().step(Step::advance(7)).step(step).expect(Expect::pin(Pin::default())).drive();
    match d {
        Err(e)=>{assert!(e.starts_with("portable drive cannot wait"));data.push(255);}
        Ok(d)=>{
            encoded(&d);
            data.push(u8::try_from(d.inputs.len()).expect("length exceeds field width"));
            for input in d.inputs {
                let code=match input.event.kind {
                    InputKind::Pressed(_) if tag==9=>12,InputKind::Pressed(_)=>1,InputKind::Released(_)=>2,
                    InputKind::Pointer(_)=>5,InputKind::Message(_)=>6,InputKind::Axis(..)=>7,_=>unreachable!()
                };
                data.push(code);
                data.extend(input.enqueue.0.to_le_bytes());
            }
            data.extend(d.pins[0].tick.0.to_le_bytes());
            data.extend(d.pins[0].input_cursor.to_le_bytes());
        }
    }
    vector("plan",&data);
}
fn append(dst:&mut Vec<u8>,s:&str){
    dst.extend((u32::try_from(s.len()).expect("length exceeds field width")).to_le_bytes());
    dst.extend(s.as_bytes());
}
pub fn vectors(){
    for [x,y] in [[1.5,2.25],[0.5,-0.25],[-0.0,0.0],[f32::INFINITY,f32::NAN],[f32::MAX,f32::from_bits(1)]] {
        let mut data=x.to_le_bytes().to_vec();
        data.extend(y.to_le_bytes());
        data.extend(pair([x,y]).as_bytes());
        vector("pair",&data);
    }
    let mut varied=new().drive().unwrap();
    varied.identity=Identity{logic:0x1020304050607080,content:u64::MAX};
    varied.arguments=vec![0,1,2,3,0,255];
    encoded(&varied);
    let mut bindings=exact_game_input::Bindings::new();
    bindings.bind_action(Player(0),"jump","Space").unwrap();
    bindings.bind_action(Player(1),"fire","KeyF").unwrap();
    bindings.bind_composite(Player(0),"move",exact_game_input::Composite::wasd(),Default::default()).unwrap();
    for p in [0,1,2] {
        let actions=PlayerStart::from_bindings(Player(p),&bindings).actions;
        bindings.each(|owner,name,_,config| {
            vector("binding",&[p as u8,owner.0 as u8,config.is_some() as u8,actions.iter().any(|s|s==name) as u8]);
        });
    }
    let range=JournalRange::SinceTicks(u64::MAX);
    for e in [Expect::world(Condition::new("ok🔥",check)),Expect::cue("é",None,3,range),
              Expect::cue("a",Some(exact_game_core::Entity{index:4,generation:1}),3,range),
              Expect::message("hi",0,JournalRange::SinceLastStep),
              Expect::look(Look{target:LookTarget::instance((3,4),vec![0,255]),view:99,inside_view:false,inside_safe_area:false,at_least_points:None}),
              Expect::budget(Budget{kind:BudgetKind::RowsWritten,at_most:3}),Expect::pin(Pin::default())] {
        caption(Line::Expect(e));
    }
    for t in [0,1,4,u64::MAX] {for tag in 0..12 { plan(tag,t); }}
    for names in [&["right","left","right"][..],&["","😀","ñ","a","A","a","\0"],&[],&["z","aa","b","aa"]] {
        let mut data=vec![];
        let mut input=vec![];
        for name in names {append(&mut input,name);}
        data.extend((u32::try_from(input.len()).expect("length exceeds field width")).to_le_bytes());
        data.extend(input);
        for name in PlayerStart::new(Player(0),names).actions {append(&mut data,&name);}
        vector("names",&data);
    }
    for value in [-0.0,0.0,1.0,1.5,-1.5,-0.0078125,0.0078125,0.0078124995,100_000_000.,f32::NAN,f32::INFINITY] {
        let d=new().step(Step::pointer(Player(0),3,PointerPhase::Down,[value,0.])).drive().unwrap();
        let InputKind::Pointer(p)=&d.inputs[0].event.kind else {panic!()};
        vector("unit",&[value.to_le_bytes(),p.position[0].to_le_bytes()].concat());
    }
    for r in [JournalRange::SinceLastStep,JournalRange::SinceTicks(0),JournalRange::SinceTicks(u64::MAX)]{
        let mut data=vec![u8::from(matches!(r,JournalRange::SinceLastStep))];
        data.extend(if let JournalRange::SinceTicks(n)=r {n}else{0}.to_le_bytes());
        data.extend(r.to_string().as_bytes());
        vector("range",&data);
    }
    for b in [BudgetKind::RowsWritten,BudgetKind::RowsPropagated,BudgetKind::PagesCopied,BudgetKind::BytesUploaded] {
        let mut data=vec![b as u8];
        data.extend(b.to_string().as_bytes());
        vector("budget_name",&data);
        for limit in [0,1,u64::MAX] {
            for ticks in [0,1,3] {
                let r=new().step(Step::advance(ticks)).expect(Expect::budget(Budget{kind:b,at_most:limit})).run::<GameClock>();
                let mut data=vec![b as u8,u8::try_from(ticks).unwrap(),r.lines[1].status as u8,exact_game_core::Counters::COUNTED as u8];
                data.extend(limit.to_le_bytes());
                data.extend(r.lines[1].seen.as_bytes());
                vector("budget",&data);
            }
        }
    }
    for t in [1,2,3,10] {
        let r=new().step(Step::wait(Condition::new("tick two",check),t)).step(Step::advance(1)).run::<GameClock>();
        vector("wait",&[u8::try_from(t).unwrap(),r.lines[0].status as u8,r.lines[1].status as u8,u8::try_from(r.stopped_at.0).unwrap()]);
    }
    for offsets in [&[][..],&[0,0,1],&[1,0],&[2],&[1,1],&[0,3]] {
        let args=offsets.iter().map(|&t|RollbackInput::new(t,Player(0),InputKind::Pressed("a".into()))).collect();
        let r=new().step(Step::rollback_with(2,args)).run::<GameClock>();
        let mut data=vec![r.lines[0].status as u8];
        data.extend(offsets.iter().map(|&t|u8::try_from(t).unwrap()));
        vector("rollback",&data);
        let mut trace=vec![2,u8::try_from(offsets.len()).expect("length exceeds field width")];
        trace.extend(offsets.iter().map(|&n|u8::try_from(n).unwrap()));
        trace.extend([r.lines[0].status as u8,u8::try_from(r.stopped_at.0).unwrap()]);
        vector("resim",&trace);
    }
    let r=new().step(Step::record_replay()).step(Step::record_replay()).run::<GameClock>();
    vector("recording",&[r.lines[0].status as u8,r.lines[1].status as u8]);
    let base=new().expect(Expect::pin(Pin::default())).run::<GameClock>();
    let pin=&base.pins[0];
    for world in [None,Some(pin.world),Some(!pin.world)]{
        for emitted in [None,Some(pin.emitted),Some(!pin.emitted)]{
            let r=new().expect(Expect::pin(Pin{world,emitted,state:None})).run::<GameClock>();
            let mut data=vec![world.is_some() as u8+2*emitted.is_some() as u8,r.lines[0].status as u8];
            for n in [pin.world,pin.emitted,world.unwrap_or(0),emitted.unwrap_or(0)] {data.extend(n.to_le_bytes());}
            vector("pin",&data);
        }
    }
    for v in [[320.,200.,1.,0.],[0.,1.,1.,0.],[-1.,2.,1.,0.],[1.,1.,f32::NAN,0.],[1.,1.,1.,-1.],[1.,1.,0.,0.]] {
        let [w,h,scale,inset]=v;
        let s=Start::new(&(),1,Identity::default()).view(ViewStart::new(3,w,h,scale).safe_area(inset,0.,0.,0.));
        let r=Scenario::new("view",s).run::<GameClock>();
        let mut data=vec![if r.passed(){0}else if r.refusal_details[0].contains("zero pixels"){2}else{1}];
        for n in v {data.extend(n.to_le_bytes());}
        for n in [w,h] {data.extend(((n*scale+0.5) as u32).to_le_bytes());}
        vector("dimensions",&data);
    }
    for (id,x,y) in [(3,0.,0.),(9,0.,0.),(3,320.,120.),(3,2.,240.),(3,-1.,1.),(3,0.,f32::NAN)]{
        let r=new().step(Step::pointer(Player(0),id,PointerPhase::Down,[x,y])).run::<GameClock>();
        let mut data=vec![(id==3) as u8,if r.refusal_details.is_empty(){0}else if r.refusal_details[0].contains("absent"){1}else if r.refusal_details[0].contains("not finite"){2}else{3}];
        data.extend(x.to_le_bytes());data.extend(y.to_le_bytes());
        vector("point",&data);
    }
}

fn encoded(d:&Drive) {
    let mut row=Vec::new();
    for n in [d.seed,d.identity.logic,d.identity.content] {row.extend(n.to_le_bytes());}
    row.extend((u32::try_from(d.arguments.len()).expect("length exceeds field width")).to_le_bytes());
    row.extend(&d.arguments);
    let mut inputs=Vec::new();
    for e in &d.inputs {
        let wire=exact_game_core::data::encode(&e.event);
        inputs.extend((u32::try_from(wire.len()).expect("length exceeds field width")).to_le_bytes());
        inputs.extend(e.enqueue.0.to_le_bytes());
        inputs.extend(wire);
    }
    row.extend((u32::try_from(inputs.len()).expect("length exceeds field width")).to_le_bytes());
    row.extend(inputs);
    row.push(u8::try_from(d.pins.len()*2).unwrap());
    for pin in &d.pins {row.extend(pin.tick.0.to_le_bytes());row.extend(pin.input_cursor.to_le_bytes());}
    row.extend(d.encode());
    vector("wire",&row);
}
