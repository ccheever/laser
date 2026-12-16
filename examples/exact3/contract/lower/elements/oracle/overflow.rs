include!("abi/elements.rs");
const ABSENT:u32=u32::MAX;
fn main() {
    std::panic::set_hook(Box::new(|_|{}));
    let mut cases=0;
    let mut caught=0;
    for (base,instance) in [(0,0),(0,u32::MAX),(u32::MAX-1,1),(u32::MAX,1),(u32::MAX,u32::MAX)] {
        let expected=std::panic::catch_unwind(||base+instance);
        let mut published=Vec::new();
        let actual=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{
            let draft=ClNodeSite{instance,..Default::default()};
            let result=cl_elements_attach(&draft,ClElementsAddress::default(),&[],&[],1,base,0,0,0,&mut []).unwrap();
            // CARRY
            published.push(result.site.instance);
            result.site.instance
        }));
        assert_eq!(expected.is_err(),actual.is_err());
        if expected.is_err(){caught+=1;}
        assert_eq!(published,expected.as_ref().ok().copied().into_iter().collect::<Vec<_>>());
        assert_eq!(expected.ok(),actual.ok());
        cases+=1;
    }
    println!("{cases} {caught}");
}
