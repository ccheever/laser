use exact_layout::*;
fn event(op:u32,product:u32,args:&[u32],result:&[u32]){
    let mut r=[0;24];
    r[..2].copy_from_slice(&[op,product]);
    r[2..2+args.len()].copy_from_slice(args);
    let mut d=[0;16];
    d[..result.len()].copy_from_slice(result);
    lb_native::record_packet(&r,&d)
}
fn pack(row:&mut [u32],text:&str){
    row[0]=text.len() as u32;
    for (i,b) in text.bytes().enumerate(){row[1+i/4]|=(b as u32)<<((i%4)*8)}
}
#[derive(Default)]
struct Tree{inner:SimpleTree,nodes:Vec<(NodeKey,[u32;16])>}
impl Tree{
    fn insert(&mut self,parent:Option<NodeKey>,style:BoxStyle)->NodeKey{
        let mut d=[0;16];
        let pixels=|v|match v{LengthValue::Auto=>0,LengthValue::Px(n)=>n as u32,_=>panic!()};
        let columns=style.column_style();
        let id=parent.map_or(0,|p|1+self.nodes.iter().position(|(n,_)|*n==p).unwrap() as u32);
        d[..8].copy_from_slice(&[1,id,style.display as u32,pixels(style.size[0]),pixels(style.size[1]),
            columns.count.map_or(0,|n|u32::from(n.get())),pixels(columns.gap),(columns.fill==ColumnFill::Auto) as u32]);
        let n=self.inner.insert(parent,style);
        self.nodes.push((n,d));n
    }
    fn set_text(&mut self,node:NodeKey,text:String){
        let entry=self.nodes.iter_mut().find(|(n,_)|*n==node).unwrap();
        pack(&mut entry.1[8..],&text);
        self.inner.set_text(node,text)
    }
    fn finish(self,product:u32)->SimpleTree{
        for (i,(_,d)) in self.nodes.iter().enumerate(){event(37,product,&[i as u32],d)}
        event(37,product,&[self.nodes.len() as u32],&[]);
        self.inner
    }
}
fn answer(id:u32,w:LayoutUnit,h:LayoutUnit){
    let mut d=[0;16];d[0]=3;
    pack(&mut d[1..],&format!("{} × {} px\n",w.to_f64(),h.to_f64()));
    event(38,id,&[2,w.raw() as u32,h.raw() as u32],&d);
}
#[test]
fn product_boundaries(){
    let mut state=171717_u32;
    for id in 0..6{
        event(38,id,&[0],&[1,64]);
        event(38,id,&[1],&[if matches!(id,3|4){4}else{2}]);
        event(38,id,&[3],&[4]);
        for i in 0..=5{event(37,id,&[i+20],&[])}
        event(37,id,&[u32::MAX],&[]);
        if id==3{
            for x in [0,44*64-1,44*64,44*64+1,u32::MAX]{
                event(38,id,&[2,0,0,x],&[if x==44*64{3}else{5}]);
            }
        }else{
            for w in [0,1,32,63,64,128,-1,i32::MIN,i32::MAX]{
                answer(id,LayoutUnit::from_raw(w),LayoutUnit::from_raw(w.wrapping_neg()));
            }
            for _ in 0..512{
                state=state.wrapping_mul(1664525).wrapping_add(1013904223);
                answer(id,LayoutUnit::from_raw(state as i32),LayoutUnit::from_raw(state.rotate_left(11) as i32));
            }
        }
    }
}
