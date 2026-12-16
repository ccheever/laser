use exact_plan::EventKind;
use contract_syntax::{Span,Attr};

fn err<T>(id:&'static str,message:impl Into<String>,span:Span)->Result<T,LowerError>{
    Err(LowerError{id,message:message.into(),span})
}

struct Visit { errors:Vec<LowerError> }
impl Visit {
    fn gesture(&mut self, events:&[EventKind], spec:&str) {
        let span=&Span::default();
        let expanded:&[Attr]=&[];
        let handlers:Vec<_>=events.iter().map(|e|(*e,())).collect();
        let parsed_gesture=exact_motion::gesture::parse_gesture_dsl(spec).ok();
        // GESTURE
    }
}

#[test]
fn gesture_vectors(){
    use EventKind::*;
    let all=[Transformgeometry,Transformrelease,Swiperight,Swipeleft,Detentrelease,
        Heightrelease,Dblclick,Longpress,Panrelease,Pan];
    for spec in [// FIXTURES
    ]{
        let dsl=exact_motion::gesture::parse_gesture_dsl(spec).ok();
        let clauses=dsl.iter().flat_map(|d|d.clauses.iter().flat_map(gesture_row)).collect::<Vec<_>>();
        for mask in [0u32,1,2,3,511,512,1021,1022,1023,256,257,258,259,384,4,8,16,32,64,128] {
            let events=all.iter().enumerate().filter_map(|(i,e)|(mask&(1<<i)!=0).then_some(*e)).collect::<Vec<_>>();
            let mut visit=Visit{errors:vec![]};
            visit.gesture(&events,spec);
            let errors=visit.errors.iter().map(|e|e.message.as_str()).collect::<Vec<_>>();
            let ids=events.iter().map(|e|*e as u32).collect::<Vec<_>>();
            println!("GESTURE\t{}",serde_json::json!([spec,dsl.is_some(),clauses,ids,errors]));
        }
    }
}
