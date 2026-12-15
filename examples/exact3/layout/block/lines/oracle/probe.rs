#[test]
fn line_adapter_probes(){
    for route in ["line","hash","finish","put","find"]{
        for skip in [false,true]{
            SKIP.with(|s|s.set(if skip{route}else{""}));
            let record=LineRecord{height:U::from_raw(67),..Default::default()};
            let result=match route{
                "line"=>line_boxes(&[record])[0].1.raw() as u64,
                "hash"|"finish"=>{
                    let mut p=Pending::default();
                    p.push(record);
                    p.push(LineRecord::default());
                    let _=p.last_mut();
                    DIGEST
                }
                _=>{
                    let mut shifts=Shifts::default();
                    let k=NodeKey{index:10,generation:4};
                    STORE;
                    shifts.node(k).x.raw() as u64
                }
            };
            eprintln!("line-bypass {route} {skip} {result}");
        }
    }
    SKIP.with(|s|s.set(""));
}
