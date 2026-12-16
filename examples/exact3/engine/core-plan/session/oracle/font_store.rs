use exact_core::{CoreFault,layout_seam::LayoutRefusalKey,style_ir::BodyFont};

struct Font {host:BodyFont, size:Size}
struct MountedState<const SELECT:u32>(Font);
struct ActionError;
include!("original_font_store.rs");

impl<const SELECT:u32> MountedState<SELECT> {
    fn parts_mut(&mut self)->Option<((),Option<&mut Font>)>{Some(((),Some(&mut self.0)))}
}
fn bits(body:BodyFont)->u64{body.points().to_bits().into()}
fn words(size:Size)->[u64;2]{
    match size {
        Size::Host=>[0,0],
        Size::Fixed(body)=>[1,bits(body)],
        Size::Share(ratio)=>[2,ratio.to_bits()],
    }
}

pub fn cases(){
    command_cases();
    let body=|points|BodyFont::from_points(points).unwrap();
    for (i,initial) in [1.,11.,16.25,99.,3355443.].into_iter().enumerate(){
        let label=format!("font_store_{i}");
        let mut state=MountedState::<{exact_core_plan::ROOT_FONT}>(Font{host:body(initial),size:Size::Host});
        let record=|op,input:&[u64],output:&[u64]|super::record(&label,op,"",&[],input,0,output);
        record(0,&[0,1,1,u32::MAX.into()],&[0,1]);
        record(203,&[bits(state.0.host)],&[]);
        for size in [Size::Host,Size::Fixed(body(9.25)),Size::Share(0.5),Size::Share(1.25),
                     Size::Fixed(body(2.)),Size::Share(0.01),Size::Host] {
            state.0.size=size;
            let [kind,payload]=words(size);
            record(204,&[kind,payload],&[]);
            for points in [20.,13.125,100.,3355443.,0.25] {
                let next=body(points);
                let resolved=match state.0.size.resolve(next){
                    Ok(value)=>bits(value),
                    Err(CoreFault::InvalidPlan)=>1<<32,
                    Err(CoreFault::LayoutRefused(LayoutRefusalKey::FontRange))=>2<<32,
                    other=>panic!("font result {other:?}"),
                };
                record(207,&[bits(next)],&[resolved]);
                for accepted in [false,true]{
                    let ok=accepted && resolved<=u32::MAX as u64;
                    let result=state.resized(next,if ok {Ok(())}else{Err(ActionError)});
                    assert_eq!(result.is_ok(),ok);
                    record(206,&[ok.into(),bits(next)],&[]);
                    record(205,&[],&[kind,payload,bits(state.0.host)]);
                }
            }
        }
    }
}

use exact_plan::Value;
type Command=(String,Vec<Value>);
struct RootFont { host:BodyFont, forward:bool, roots:Vec<exact_core::SlotId> }
#[derive(Default)]
struct Turn { applied:Vec<u64> }
impl Turn {
    fn set_body_font(&mut self,roots:&[exact_core::SlotId],body:BodyFont)->Result<(),CoreFault>{
        assert_eq!(roots.len(),2);
        self.applied.push(bits(body));
        Ok(())
    }
}
include!("original_font_command.rs");

fn command_cases(){
    let root=|v:Vec<Value>|(ROOT_FONT_COMMAND.to_owned(),v);
    let mut offers=vec![root(vec![]),root(vec![Value::Unit]),root(vec![Value::Bool(true)]),
        root(vec![Value::Number(12.),Value::Number(7.)]),
        ("setRootFontSizes".to_owned(),vec![Value::Number(6.)])];
    for v in [-1.,0.,0.125,11.,17.25,3355443.,3355444.,1e80,f64::INFINITY,f64::NAN]{
        offers.push(root(vec![Value::Number(v)]));
    }
    for text in ["","medium","Medium","100%","125%","12.5%","+1e2%","2% "," 5%",
                 "20px","-12%","0%","1e30%","1e-100%","1..2%","🐾"]{
        offers.push(root(vec![Value::str(text)]));
    }
    for forward in [false,true]{
        let font=RootFont{host:BodyFont::from_points(13.25).unwrap(),forward,
            roots:vec![exact_core::SlotId::initial(0),exact_core::SlotId::initial(2)]};
        for (i,first) in offers.iter().enumerate(){
            let label=format!("font_cmd_{}_{}",u8::from(forward),i/4);
            for second in &offers {
                let mut commands=vec![first.clone(),("next".into(),vec![]),second.clone()];
                let mut data=String::new();
                let mut put=|text:&str|{
                    let first=data.len() as u64;
                    data.push_str(text);
                    first|((data.len() as u64)<<32)
                };
                let mut rows=Vec::new();
                let mut decisions=Vec::new();
                for (name,args) in &commands {
                    let (kind,payload,text)=match args.as_slice(){
                        [v] if v.as_number().is_some()=>(1,v.as_number().unwrap().to_bits(),""),
                        [v] if v.as_str().is_some()=>(0,0,v.as_str().unwrap()),
                        _=>(2,0,""),
                    };
                    rows.extend([put(name),args.len() as u64,kind,payload,put(text)]);
                    let mut only=vec![(name.clone(),args.clone())];
                    let mut notices=Vec::new();
                    font.stage(&mut Turn::default(),&mut only,&mut notices).unwrap();
                    decisions.push(if !only.is_empty(){2}else if notices.is_empty(){1}else{0});
                }
                let mut turn=Turn::default();
                let mut journal=Vec::new();
                let result=font.stage(&mut turn,&mut commands,&mut journal).unwrap();
                assert!(turn.applied.len()<=1);
                let mut answer=vec![u64::from(result.is_some())];
                answer.extend(result.map_or([0,0],words));
                answer.extend([turn.applied.first().copied().unwrap_or(0),commands.len() as u64,journal.len() as u64]);
                answer.extend(decisions);
                super::record(&label,208,&data,&rows,&[bits(font.host),forward.into()],0,&answer);
            }
        }
    }
}
