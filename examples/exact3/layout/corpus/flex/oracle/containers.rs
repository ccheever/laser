fn tape(c:&C,v:&mut Vec<i32>){
    for p in &c.properties{
        let [k,t,a,_,_,n]=crate::pack(p,&mut vec![]);
        assert_eq!(n,0);
        v.extend([k,t,a]);
    }
    for extra in &c.extra{
        match extra{
            Extra::FlexFactor(g,x)=>v.extend([-2,*g as i32,x.to_bits() as i32]),
            Extra::Wide(name,x)=>{
                let id=["width","height","min-width","min-height","max-width","max-height","flex-basis"]
                    .iter().position(|k|k==name).unwrap();
                v.extend([-3,id as i32,*x]);
            }
            _=>unreachable!()
        }
    }
    v.extend([-1,0,0]);
    for item in &c.parts{
        if let super::Part::Box(child)=item{tape(child,v)}else{unreachable!()}
    }
}

pub(super) fn containers(){
    for d in 0..4 {
        for w in 0..3 {
            for j in 0..6 {
                for a in 0..7{
                    let z=(d+w+j+a)%2;
                    let value=(d,w,z as u8,6401,1024*z as u16,3*w as u16,17*z as u16,j,a,
                        vec![(0,0.,1.,0,0,0),(11,1.25,0.5,1,8192,64)]);
                    let h=[d,w,z,6401,1024*z,3*w,17*z,j,a];
                    let items=[0,0,1f32.to_bits() as i32,0,0,0,11,1.25f32.to_bits() as i32,0.5f32.to_bits() as i32,1,8192,64];
                    let mut t=vec![];
                    tape(&document(value),&mut t);
                    println!("{}",serde_json::json!(["flexdraw",h,items,t]));
                }
            }
        }
        for min in [-7,-1,0,1,32767] {
            for max in [0,4096]{
                let mut t=vec![];
                tape(&edge((d,16777215,vec![(16777217,17,1.,0.,min,max)])),&mut t);
                let items=[16777217,17,1f32.to_bits() as i32,0,min,max];
                println!("{}",serde_json::json!(["flexdraw",[d,16777215],items,t]));
            }
        }
    }
}
