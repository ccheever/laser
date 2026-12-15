use super::*;
use exact_game_core::{Game, Sim, Input, InputKind, Player, Registration, World, Identity, Tick, InputEvent};
use std::cell::Cell;
thread_local! { static TICKS: Cell<u32> = const {Cell::new(0)}; }
struct Empty;
impl Game for Empty {
    type Args=();
    fn registration()->Registration { Registration::new() }
    fn setup(_: &mut World,_:&()) {}
    fn tick(_: &mut World,_:&Input,_:&()) { TICKS.set(TICKS.get()+1); }
}
fn case(pins:&[(u64,u64)], inputs:&[u64], h:History) {
    let mut d=Scenario::new("drive",Start::new(&(),5,Identity::default())).drive().unwrap();
    d.pins=pins.iter().map(|&(tick,input_cursor)|DrivePin{tick:Tick(tick),input_cursor}).collect();
    d.inputs=inputs.iter().map(|&t|DriveInput{enqueue:Tick(t),event:InputEvent{
        at:Tick(t),player:Player(0),kind:InputKind::Pressed("right".into())}}).collect();
    TICKS.set(0);
    let loads=Cell::new(0);
    let result=drive_history_with::<Empty>(&d.encode(),h,&|save|{
        loads.set(loads.get()+1);
        Sim::load::<Empty>(save).map_err(|e| e.to_string())
    });
    let code=match &result {
        Ok(hashes)=>{assert_eq!(hashes.iter().map(|x|x.tick.0).collect::<Vec<_>>(),pins.iter().map(|x|x.0).collect::<Vec<_>>());0}
        Err(e) if e.starts_with("drive pins must")=>10,
        Err(e) if e.starts_with("drive inputs must")=>11,
        Err(e) if e.starts_with("drive pin input cursor")=>12,
        Err(e) if e.starts_with("drive skipped")=>13,
        Err(e) if e.starts_with("drive pin precedes")=>16,
        Err(e)=>panic!("{e}"),
    };
    let mut data=vec![h as u8,code,loads.get(),u8::try_from(TICKS.get()).unwrap(),u8::try_from(pins.len()).expect("length exceeds field width"),u8::try_from(inputs.len()).expect("length exceeds field width")];
    for n in pins.iter().flat_map(|&(tick,cursor)|[tick,cursor]).chain(inputs.iter().copied()){
        data.extend(n.to_le_bytes());
    }
    vector("drive",&data);
}
pub fn vectors() {
    trace_limits();
    decode_refusals();
    failures();
    for h in History::ALL {
        for (pins,inputs) in [
            (&[(3,0),(7,0)][..],&[][..]), (&[(1,0),(2,2)],&[1,1]), (&[(1,2),(2,2)],&[1,1]),
            (&[],&[]), (&[],&[2,1]), (&[(0,0)],&[]), (&[(1,0),(0,0)],&[2,1]),
            (&[(2,4)],&[2,1]), (&[(0,1)],&[0]), (&[(0,1)],&[1]), (&[(0,2)],&[1]),
            (&[(3,0),(3,0)],&[]), (&[(3,1)],&[3,2]), (&[(1,u64::MAX)],&[]),
            (&[(3,0),(4,1)],&[2]), (&[(1,1)],&[2]), (&[(1,1),(3,0)],&[0]),
        ] { case(pins,inputs,h); }
    }
    let file=std::path::PathBuf::from(std::env::var_os("S").unwrap()).join("command.drive");
    let make=||Scenario::new("count",Start::new(&(),5,Identity::default()))
        .step(Step::advance(3)).expect(Expect::pin(Pin::default()))
        .step(Step::advance(4)).expect(Expect::pin(Pin::default()));
    for mode in ["write","loaded","restarted","uninterrupted","run","run ","","RUN"] {
        let result=drive_command::<Empty>(&[mode.into(),file.as_os_str().into()],make);
        let mut data=vec![u8::try_from(mode.len()).expect("length exceeds field width")];
        data.extend(mode.as_bytes());
        match result {
            Ok(output)=>{
                data.push(if output.is_empty(){3}else if mode=="run"{0}else{History::named(mode).unwrap() as u8});
                if !output.is_empty() {
                    for h in drive::<Empty>(&make().drive().unwrap().encode()).unwrap() {
                        for n in [h.tick.0,h.world,h.emitted] {data.extend(n.to_le_bytes());}
                    }
                }
                data.extend(output.as_bytes());
            }
            Err(e)=>{assert!(e.starts_with("usage:")); data.push(255);}
        }
        vector("command",&data);
    }
}

fn failures(){
    let file=std::path::PathBuf::from(std::env::var_os("S").unwrap());
    // Use relative names so recorded diagnostics don't depend on the checkout.
    std::env::set_current_dir(&file).unwrap();
    for (code,mode,path) in [(8,"unknown","."),(9,"run","absent-cli"),(10,"write","."),(7,"write","ignored")] {
        let reason=drive_command::<Empty>(&[mode.into(),path.into()],||{
            if code==7 {Scenario::named("absent")} else {Scenario::new("empty", Start::new(&(),0,Identity::default()))}
        }).unwrap_err();
        let host=match code {
            9=>std::fs::read(path).unwrap_err().to_string(),
            10=>std::fs::write(path,[]).unwrap_err().to_string(),
            7=>Scenario::named("absent").drive().unwrap_err(),
            _=>String::new(),
        };
        let name=format!("{path:?}");
        let mut row=vec![code,u8::try_from(mode.len()).expect("length exceeds field width"),u8::try_from(name.len()).expect("length exceeds field width"),u8::try_from(host.len()).expect("length exceeds field width")];
        row.extend(mode.as_bytes()); row.extend(name.as_bytes()); row.extend(host.as_bytes());
        row.extend(reason.as_bytes());
        vector("cli",&row);
    }
}

fn decode_refusals() {
    let d=Drive{arguments:vec![97,98],seed:9,identity:Identity::default(),inputs:vec![],
                pins:vec![DrivePin{tick:Tick(1),input_cursor:0}]};
    let raw=d.encode();
    let mut cases=(0..raw.len()).map(|i|raw[..i].to_vec()).collect::<Vec<_>>();
    for off in [0,30,34] {
        let mut v=raw.clone();
        v[off..off+4].copy_from_slice(&u32::MAX.to_le_bytes());
        cases.push(v);
    }
    let mut extra=raw.clone();
    extra.push(1);
    cases.push(extra);
    for input in cases{
        let err=exact_game_core::data::decode::<Drive>(&input).unwrap_err().to_string();
        let mut data=vec![u8::try_from(input.len()).expect("length exceeds field width")];
        data.extend(input);
        data.extend(err.as_bytes());
        vector("decode",&data);
    }
}

// Use the public Rust capture and scoring APIs, including actual NaN results.
fn trace_limits(){
    for (probe,goal) in [(f32::INFINITY,f32::INFINITY),(f32::from_bits(0xffc04321),0.0),
                         (-0.0,0.0),(1.0,f32::from_bits(0x7fc12345)),(f32::NEG_INFINITY,f32::NEG_INFINITY)] {
        let mut world=Sim::new::<Empty>((),1,Identity::default()).unwrap();
        let trace=FeelTrace::capture(&mut world,1,|_|probe);
        let target=FeelTarget{apex_value:goal,ticks_to_apex:1,apex_tolerance:0.,ticks_tolerance:0};
        let mut row=Vec::new();
        row.extend(goal.to_le_bytes());
        row.extend(1u64.to_le_bytes());
        row.extend(0f32.to_le_bytes());
        row.extend(0u64.to_le_bytes());
        row.extend(trace.apex_value.to_le_bytes());
        row.extend(trace.ticks_to_apex.to_le_bytes());
        row.extend(trace.final_value.to_le_bytes());
        row.extend(target.error(&trace).to_le_bytes());
        row.push(target.satisfied(&trace) as u8);
        row.extend(probe.to_le_bytes());
        vector("trace",&row);
    }
}
