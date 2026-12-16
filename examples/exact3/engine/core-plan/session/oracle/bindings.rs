mod bindings {
    use exact_core::{CoreFault,scene_delta::{Field, StringProperty}};
    use exact_core_eval::{Trap,ReadSite,QuestionSite};
    use exact_core_plan::ActionError;
    use exact_plan::{BindingsId,DerivesId};
    include!("binding_wire.rs");

    enum Destination {
        Property((),Field,BindingsId),
        Style(BindingsId),
        Derive((),(),DerivesId),
        Resource(usize),
    }
    struct Binding { target: Destination }
    struct State { order_members:bool, theme:Option<Theme> }
    struct Scope { deriving:u32 }
    #[derive(Clone, Copy)]
    struct Theme { themed:fn(&(), Field, u32)->u32 }
    fn refuse(error:ActionError, _:CoreFault) -> Trap {
        let ActionError::Trap(trap)=error else { unreachable!() };
        trap
    }
    fn scope<const DATA:bool>(binding:&Binding, state:&State)->u64 {
        let mut scope=Scope{deriving:u32::MAX};
        include!("binding_scope.rs")
    }
    fn settle(binding:&Binding, state:&State, outcome:Result<u32,Trap>)->Result<u64,Trap> {
        include!("binding_outcome.rs")
    }
    fn publish<const SELECT:u32>(err:CoreFault)->Result<(),CoreFault> {
        include!("binding_error.rs")
    }
    fn traps()->Vec<Trap> {
        use Trap::*;
        let pc=usize::MAX;
        vec![Malformed{pc},StackUnderflow{pc},UnwrapNone{pc},
             TypeMismatch{pc,op:exact_plan::Opcode::Return},WriteNotDeclared{pc,slot:0},
             BadParam{pc,index:1},BadScope{pc,depth:2},BadField{pc,index:0},BadJump{pc,target:0},
             StringTooLong{pc},CallDepth{pc},ValueTooLarge{pc},ValueTooDeep{pc},IterationLimit{pc},
             RangeCount{pc,non_finite:true},PathParameter{pc},Arity{pc,expected:1},CallLimit{pc},
             NonFiniteKey{pc},NoResult,NonFiniteSourceArgument{pc:Some(pc),argument:1},
             Constraint("limit"),SlotValue{slot:0,typed:true},MissingCapability{pc,capability:"x"},
             NonFiniteSourceArgument{pc:None,argument:1},
             PathParameter{pc}.at(ReadSite::Region(8)),StringTooLong{pc}.asking(QuestionSite::Gate)]
    }
    pub fn cases() {
        for (i,field) in [Field::Text, Field::String(StringProperty::TestId),
                Field::String(StringProperty::Id),Field::String(StringProperty::SemanticTag),
                Field::Role,Field::Heading,Field::HostStyle(1),
                Field::Border{ordinal:10,property:2}].into_iter().enumerate() {
            for target in 0..4 {
                if target!=0 && i!=0 {continue}
                let binding=Binding{target: match target {
                    0=>Destination::Property((),field,BindingsId(77)),
                    1=>Destination::Style(BindingsId(77)),
                    2=>Destination::Derive((),(),DerivesId(77)),
                    _=>Destination::Resource(usize::MAX),
                }};
                let (tag,kind)=binding_field(field);
                for option in [false,true] {
                    let state=State {order_members:option,theme:option.then_some(Theme{themed:|_,_,_|3})};
                    for data in [false,true] {
                        let pick=if data { scope::<true>(&binding,&state) } else { scope::<false>(&binding,&state) };
                        super::record("binding_scope",172,"",&[],&[target,option as u64,data as u64,77],0,&[pick]);
                    }
                    for (n,result) in std::iter::once(Ok(1)).chain(traps().into_iter().map(Err)).enumerate() {
                        if target==3 && n==0 {continue}
                        let status=binding_status(result.as_ref().err());
                        assert_eq!(n as u32,status);
                        let answer=match settle(&binding,&state,result) {
                            Ok(action)=>action,
                            Err(Trap::Reader{site:ReadSite::Binding(BindingsId(77)),..})=>6,
                            Err(Trap::Reader{site:ReadSite::Derive(DerivesId(77)),..})=>7,
                            Err(Trap::Reader{site:ReadSite::Resource(usize::MAX),..})=>8,
                            Err(Trap::Reader{site:ReadSite::Region(8),..}|Trap::SlotValue{..})=>9,
                            Err(e)=>panic!("{e:?}"),
                        };
                        super::record("binding_result",170,"",&[],&[target,tag.into(),kind.into(),status.into(),option as u64],0,&[answer]);
                    }
                }
            }
        }
        for mask in [0,exact_core_plan::CONTROLS,!exact_core_plan::CONTROLS,u32::MAX] {
            for err in [CoreFault::MalformedStyle,CoreFault::TypeMismatch,CoreFault::InvalidPlan] {
                let input=[u64::from(mask),matches!(err,CoreFault::MalformedStyle) as u64];
                let result=match mask {
                    0=>publish::<0>(err),
                    exact_core_plan::CONTROLS=>publish::<{exact_core_plan::CONTROLS}>(err),
                    u32::MAX=>publish::<{u32::MAX}>(err),
                    _=>publish::<{!exact_core_plan::CONTROLS}>(err),
                };
                super::record("binding_error",171,"",&[],&input,0,&[result.is_err() as u64]);
            }
        }
    }
}
