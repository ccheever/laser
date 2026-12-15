// Included in the private routes module of a scratch test build.
#[cfg(test)]
mod history_probe {
    use super::*;
    use crate::history_input::Input;
    use exact_plan::{Opcode as O, Stdlib};
    use exact_plan::bytecode::{Instruction,instructions};
    use std::io::Write;
    impl Input {
        pub(crate) fn record(&self,name:&str,answer:&[u8]) {
            fn hex(x:&[u8])->String { x.iter().map(|b|format!("{b:02x}")).collect() }
            let mut file=std::fs::OpenOptions::new().append(true).create(true).open(std::env::var_os("HISTORY_TRACE").unwrap()).unwrap();
            writeln!(file,"{name}\t{}\t{}\t{}",self.m.iter().map(u32::to_string).collect::<Vec<_>>().join(","),hex(&self.data),hex(answer)).unwrap();
        }
    }
    fn movement(plan:&Plan, code:&[Instruction], router:u64) {
        for allow in [true,false] {
            let mut input=Input::new(&[router as u32,(router>>32) as u32,allow as u32]);
            input.code(plan,code);
            let answer=moves::stores_live(plan,code,router,allow);
            input.record("stores_live",&[answer.is_some() as u8]);
        }
    }
    #[test]
    fn history_vectors() {
        route_instances::sample_instances();
        for authored in [true,false] {
            for root in [Option::None,Option::Some(""),Option::Some("root"),Option::Some("</script>\u{2028}-->\"Λ")] {
                let mut html=Vec::new();
                crate::tab_keys::emit(&mut html,root,authored);
                let mut input=Input::new(&[authored as u32,root.is_some() as u32]);
                input.data.extend(root.unwrap_or_default().as_bytes());
                input.record("tab_emit",&html);
            }
            Input::new(&[authored as u32]).record("tab_install",crate::tab_keys::idempotent_inline_install(authored).as_bytes());
        }
        let mut href=Input::default();
        href.data=b"x;function routeHref(r){return r}".to_vec();
        href.record("fragment_href",fragments::fragment_href(std::str::from_utf8(&href.data).unwrap()).unwrap().as_bytes());
        let arities=Stdlib::ALL.map(|f|char::from_digit(f.arity() as u32,10).unwrap()).iter().collect::<String>();
        println!("arity {arities}");
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for path in ["tests/routes/history-commits-scalar.contract","tests/routes/history-commits-split.contract",
                     "tests/routes/cold-fragment.contract","tests/routes/private-scroll-key-row.contract",
                     "tests/routes/declared-split.contract","../apps/web-fixture/back-hint/app.contract",
                     "../apps/web-fixture/tabs/app.contract","../apps/web-fixture/routes/app.contract"] {
            let source=std::fs::read_to_string(root.join(path)).unwrap();
            let raw=contract::compile(&source).unwrap_or_else(|why|panic!("{path}: {why:?}"));
            let plan=Plan::new(&raw);
            for action in &plan.actions {
                let code=instructions(plan.code(action.body)).collect::<Result<Vec<_>,_>>().unwrap();
                movement(&plan,&code,plan.router.map_or(u64::MAX,|v|v.0 as u64));
            }
            sample(&plan);
        }
        let raw=contract::compile(include_str!("../tests/routes/history-commits-scalar.contract")).unwrap();
        let plan=Plan::new(&raw);
        use O::*;
        let cases:&[&[(O,u64)]]=&[
            &[], &[(StoreSlot,0)], &[(Jump,0)], &[(Return,0),(Pop,0)],
            &[(LoadSlot,0),(StoreSlot,0)], &[(LoadSlot,1),(StoreSlot,0)],
            &[(LoadSlot,0),(Refresh,0),(StoreSlot,0)], &[(Call,255)],
            &[(LoadSlot,0),(JumpIfNone,3),(Pop,0),(StoreSlot,0)],
            &[(LoadSlot,0),(JumpIfNone,4),(Pop,0),(LoadSlot,1),(StoreSlot,0)],
            &[(LoadSlot,0),(Jump,3),(Pop,0),(StoreSlot,0)],
            &[(LoadSlot,0),(JumpIfNone,5),(Jump,5),(Return,0),(Return,0),(StoreSlot,0)],
            &[(LoadSlot,0),(JumpIfNone,5),(Pop,0),(Jump,5),(Return,0),(Return,0)],
            &[(LoadSlot,0),(JumpIfNone,5),(Pop,0),(LoadSlot,1),(Jump,5),(StoreSlot,0)],
            &[(LoadSlot,0),(Str,0),(Call,9),(StoreSlot,0)],
            &[(LoadSlot,0),(Str,0),(Call,10),(StoreSlot,0)],
            &[(LoadSlot,0),(Call,11),(StoreSlot,0)],
            &[(List,4294967295)], &[(NativeProps,2147483648)],
        ];
        for row in cases {
            let code:Vec<_>=row.iter().enumerate().map(|(pc,&(op,id))|Instruction{pc,op,args:[id,0,0],number:0.}).collect();
            movement(&plan,&code,0);
        }
    }
    fn sample(plan:&Plan) {
        let _=plan;
    }
}
