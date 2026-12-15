#[cfg(test)]
mod routes_probes {
    use super::*;
    // FIXTURES
    fn sample<const SELECT:u32>(plan:&Plan){
        let host=crate::failure_tests::test_host(Viewport{width:320.,height:640.,font:16.});
        let links=exact_core_link::dynamic(host.column);
        let admitted=Admitted::<true,SELECT>::new(plan,links).unwrap();
        let used=admitted.used();
        let has=|s:&str|used.contains_key(s) as u32;
        #[cfg(exact_native)]
        let bar=exact_core_plan::NATIVE_BAR;
        #[cfg(not(exact_native))]
        let bar=0u32;
        let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||product::<SELECT>(plan)));
        let outcome=match result{
            Ok(Ok(()))=>0,
            Ok(Err(message))=>{
                assert_eq!(message,"routes.tab: regenerate the product links with its tabs");
                1
            }
            Err(payload)=>{
                let text=payload.downcast_ref::<String>().map(String::as_str)
                    .or_else(||payload.downcast_ref::<&str>().copied()).unwrap();
                assert!(text.contains("regenerate the product links with its bar"));
                2
            }
        };
        routes_trace(format!("links [{SELECT},{},{},{},{bar},{},{},{},{outcome}]",
            links.property_mask,exact_core_plan::TABS,exact_core_plan::tabs(plan),
            has("prop.navigationKey"),has("prop.navigationBar"),has("prop.navigationScroll")));
    }
    #[test]
    fn tabs(){
        const MASK:u32=!exact_core_plan::TABS;
        let tabbed=contract::compile(&TYPED.replacen("  home","  tab home",1)).unwrap();
        sample::<MASK>(&tabbed);
        sample::<MASK>(&contract::compile(TYPED).unwrap());
        sample::<{u32::MAX}>(&tabbed);
    }
    #[cfg(exact_native)]
    #[test]
    fn bar(){
        const MASK:u32=!exact_core_plan::NATIVE_BAR;
        sample::<MASK>(&contract::compile(TYPED).unwrap());
        sample::<MASK>(&contract::compile(&UNROUTED.replace("BARRED","true")).unwrap());
    }
}
