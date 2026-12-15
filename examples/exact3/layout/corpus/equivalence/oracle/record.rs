pub(super) fn record(){
    for n in examples(){
        let(mut rows,mut p,mut x,mut text)=(vec![],vec![],vec![],vec![]);
        outline(&n,0,&mut rows,&mut p,&mut x,&mut text);
        println!("{}",serde_json::json!(["meta",rows,p,x,text,expected_structure(&n)]));
        let mut n=n;
        n.children.clear();
        let (tag,bx,by,input)=box_input(&n);
        for mode in 0..3 {
            let mut copy=n.clone();
            let mut operations=vec![];
            let active=if mode==0{swap_box_sizing(&mut copy)!=0}else{mirror(&mut copy,mode==1);true};
            if active{
                for property in &copy.properties{
                    if let Some(i)=n.properties.iter().position(|v|v==property){
                        operations.extend([-1,i as i32,0,0]);
                    }else{
                        let [k,t,a,b,_,len]=crate::pack(property,&mut vec![]);
                        assert_eq!(len,0);
                        operations.extend([k,t,a,b]);
                    }
                }
            }
            println!("{}",serde_json::json!(["box",tag,bx,by,mode,input,operations]));
        }
    }
    for (a,b,map) in differences(){
        let why=first_difference(&a,&b,&map).err();
        let labels=["presence","border box","scrollport","scroll extent","text lines","column fragments","inline pieces"];
        let (status,i,j)=match why{
            Some(why)=>{
                let i=why.split_whitespace().nth(1).unwrap().parse::<usize>().unwrap();
                let status=labels.iter().position(|k|why.starts_with(&format!("box {i} {k}:"))).unwrap()+1;
                (status,i,map[i])
            }
            None=>(0,0,0),
        };
        println!("{}",serde_json::json!(["difference",frame_tape(&a),frame_tape(&b),map,status,i,j]));
    }
    for (axis,x,w) in [(177,32,14),(31,-40,91),(-17,65,1),(0,7,8)]{
        println!("{}",serde_json::json!(["flip",axis,x,w,axis-x-w]));
    }
}
