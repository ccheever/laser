// The macro body here is an unchanged copy from the reference checkout.
#[path="data.rs"] mod data;
include!(concat!(env!("TMPDIR"),"/abi/derive.rs"));
fn main() {
    let checked=std::env::args().nth(1).unwrap()=="yes";
    let old=std::panic::take_hook();
    std::panic::set_hook(Box::new(|_|{}));
    for kind in ["struct T(#[data(tag=4294967295)]u8,{}u8);",
                 "enum T {#[data(tag=4294967295)]A,{}B}"] {
        for next in ["","#[data(tag=7)]"] {
            let source=kind.replace("{}",next);
            let result=std::panic::catch_unwind(||data::derive(source.parse().unwrap()).unwrap());
            let mut rows=[GdrSlot::default();2];
            assert_eq!(gdr_slot(&mut rows,0,&[],true,false,false,checked,u32::MAX).unwrap().code,0);
            let decision=gdr_slot(&mut rows,1,&[],!next.is_empty(),false,false,checked,7).unwrap();
            assert_eq!(result.is_err(),checked,"{source}");
            assert_eq!(result.is_err(),decision.code==4,"{source}");
            if let Ok(tokens)=result {
                let got=if next.is_empty(){0}else{7};
                assert!(tokens.to_string().contains(&format!("tag : {got}u32")));
                assert_eq!(decision.code,0);
                assert_eq!(rows[1].tag,got);
            }else{
                assert_eq!(rows[1],GdrSlot::default());
            }
            println!("compared");
        }
    }
    std::panic::set_hook(old);
}
