#[path="abi/visual_driver.rs"] mod k;

fn main() {
    let mut checked=0;
    for row in include_str!("visual.jsonl").lines() {
        let input:serde_json::Value=serde_json::from_str(row).unwrap();
        let source=input[1].as_str().unwrap();
        let accepted=contract::compile(source).is_ok();
        let mut dst=[u32::MAX;6];
        let mut log=vec![];
        for step in 12..=19 {
            let stage=k::cli_driver_compile(0,u32::MAX,0,false,false,&log,&mut dst).unwrap();
            assert_eq!(stage,step);
            log.extend([step,0,u32::MAX,u32::from(!accepted && step==19)]);
        }
        let stage=k::cli_driver_compile(0,u32::MAX,0,false,false,&log,&mut dst).unwrap();
        assert_eq!(stage==0,accepted);
        checked+=1;
    }
    for names in ["Card","Card, Row"] {
        let src=format!("use {names} from \"./ui.contract\"\ncomponent App\n  view\n    Card()\n");
        let error=contract::compile(&src).unwrap_err();
        assert_eq!(error.id.as_str(),"contract-use-unresolved");
        let text=names.replace(", ","");
        let mut ends=vec![4];
        if text.len()>4 {ends.push(text.len() as u32);}
        let mut dst=vec![0;error.message.len()];
        let n=k::cli_driver_unresolved(text.as_bytes(),&ends,b"./ui.contract",&mut dst).unwrap();
        assert_eq!(n as usize,error.message.len());
        assert_eq!(dst.as_slice(),error.message.as_bytes());
    }
    println!("visual driver inputs {checked}");
}
