use exact_js_test262::{
    meta::{Meta, Negative},
    run::{judge, End, Run, State},
    Called, Phase, Refused,
};

mod judge_bridge {
    use super::*;
    include!("adapter/judge.rs");
}
fn judgments() {
    let loaded = "Test262:HarnessLoaded\n";
    let mut i = 0;
    for phase in [
        None,
        Some(Phase::Parse),
        Some(Phase::Resolution),
        Some(Phase::Runtime),
    ] {
        for end in [
            End::Completed,
            End::Threw {
                name: Some("E".into()),
                message: "msg".into(),
            },
            End::Threw {
                name: None,
                message: "abc".into(),
            },
            End::Threw {
                name: Some("F".into()),
                message: "é".into(),
            },
            End::Trapped("why".into()),
            End::RunRefused("code".into(), "txt".into()),
            End::Refused(Refused::Unsupported {
                code: "c".into(),
                detail: "d".into(),
                at: None,
            }),
            End::Refused(Refused::Error {
                phase: Phase::Parse,
                name: "E".into(),
                detail: "d".into(),
                at: Some(100),
            }),
            End::Refused(Refused::Error {
                phase: Phase::Resolution,
                name: "E".into(),
                detail: "d".into(),
                at: Some(101),
            }),
            End::Refused(Refused::Error {
                phase: Phase::Parse,
                name: "F".into(),
                detail: "d".into(),
                at: Some(101),
            }),
            End::Refused(Refused::Error {
                phase: Phase::Parse,
                name: "E".into(),
                detail: "d".into(),
                at: Some(99),
            }),
            End::Refused(Refused::Error {
                phase: Phase::Parse,
                name: "E".into(),
                detail: "d".into(),
                at: None,
            }),
        ] {
            for (raw,async_run,printed,called) in [
                (false,false,Some(loaded),None),(false,false,None,None),
                (false,true,Some("Test262:HarnessLoaded\r\nTest262:AsyncTestComplete\n"),None),
                (false,true,Some("Test262:HarnessLoaded\nTest262:AsyncTestComplete\nTest262:AsyncTestFailure:x\n"),None),
                (false,true,Some(loaded),None),(false,false,Some(loaded),Some(0)),
                (false,false,Some(loaded),Some(loaded.len())),(true,false,Some(""),Some(0)),
                (true,false,Some("é"),Some(1)),(true,false,Some(""),Some(2)),(true,false,None,None)
            ]{
                let mut m=Meta::default();
                m.negative=phase.map(|phase|Negative{phase,name:"E".into()});
                if raw {m.flags.push("raw".into());}
                if async_run {m.flags.push("async".into());}
                let r=Run{end:end.clone(),printed:printed.map(String::from),test_start:100,
                   called:called.map(|printed|Called{name:"eval",printed})};
                let expected=judge(&m,&r);
                assert_eq!(judge_bridge::judge(&m,&r),expected,"{r:?} {m:?}");
                // Keep the cross-build replay compact while including each precedence case.
                if (phase.is_some() && !matches!(end,End::Completed|End::Threw{..}) && (called.is_some() || async_run || raw)) ||
                   (phase.is_some() && matches!(end,End::Threw{..}) && (async_run || raw)) {continue}
                let (tag,actual,name,detail,at)=match &end{
                    End::Completed=>(0,0,None,"",None),
                    End::Refused(Refused::Error{phase,name,detail,at})=>(1,*phase as u32+1,Some(name.as_str()),detail.as_str(),*at),
                    End::Refused(Refused::Unsupported{code,detail,at})=>(2,0,Some(code.as_str()),detail.as_str(),*at),
                    End::Trapped(why)=>(3,0,None,why.as_str(),None),
                    End::RunRefused(code,detail)=>(4,0,Some(code.as_str()),detail.as_str(),None),
                    End::Threw{name,message}=>(5,0,name.as_deref(),message.as_str(),None)
                };
                let msg=match &expected {State::Failed(s)|State::Unsupported(s)=>s.as_str(),_=>""};
                let result=((expected.index() as u64)<<32)+msg.len() as u64;
                let p=phase.map_or(0,|v|v as u32+1);
                println!("pub fn test_judge_{i}() -> bool:\n\tvar d: FixedArray[u8,192]=fixed_new()");
                println!("\tlet n=t262_judge(phase:{p},expect:b\"E\",raw:{raw},async_run:{async_run},end:{tag},actual:{actual},named:{},name:{},detail:{},known:{},at:{},start:100,printed:{},log:{},called:{},builtin:b\"eval\",offset:{},edit dst:d.as_mut_slice())",name.is_some(),bytes(name.unwrap_or("")),bytes(detail),at.is_some(),at.unwrap_or(0),printed.is_some(),bytes(printed.unwrap_or("")),called.is_some(),called.unwrap_or(0));
                println!("\treturn n=={result} and d.as_slice().eq_at(0,{})",bytes(msg));
                i+=1;
            }
        }
    }
}
