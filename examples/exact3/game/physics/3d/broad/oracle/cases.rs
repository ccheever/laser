use super::*;
fn put(w:&mut Vec<u32>,b:Aabb){
    for p in [b.min,b.max]{w.extend([p.x,p.y,p.z].map(f32::to_bits));}
}
fn trace(limit:Option<usize>,stale:bool,ops:&[(u32,u32,Aabb)]){
    let mut t=Tree::default();
    t.stale=stale;
    t.pair_bound=limit;
    let mut w=vec![limit.is_some() as u32,limit.unwrap_or(0) as u32,stale as u32,ops.len() as u32];
    for &(op,id,b) in ops{
        w.extend([op,id]);put(&mut w,b);
        let at=w.len();
        w.push(0);
        match op{
            0=>t.update(id,b),
            1=>t.remove(id),
            2=>t.query(b,|j|w.push(j)),
            3=>t.overlapping(|a,b|w.extend([a,b])),
            _=>unreachable!()
        }
        w[at]=(w.len()-at-1) as u32;
        describe(&t,&mut w);
    }
    print!("tree ");
    for value in w{for b in value.to_le_bytes(){print!("{b:02x}");}}
    println!();
}
fn area(x:f32,y:f32,z:f32,r:f32)->Aabb{
    let p=V::new(x,y,z);
    Aabb{min:p-V::splat(r),max:p+V::splat(r)}
}
pub(super) fn run(){
    let all=area(0.,0.,0.,256.);
    let a=area(0.,0.,0.,1.);
    let b=area(3.,0.,0.,1.);
    let see=(2,0,all);
    let list=(3,0,all);
    trace(None,false,&[see,list,(1,u32::MAX,a),(0,0,a),see,list,(0,0,a),(0,0,b),see,list,(1,0,a),(1,0,a),see,list]);
    for n in [1,2,3,4,8,9,12,16,20,24]{
        let mut events=vec![];
        for i in 0..n{events.push((0,i,a));}
        events.extend([list,list,see,(0,0,b),list,see,(1,n-1,b),list,(0,n-1,a),list]);
        let expected=(n*(n-1)/2) as usize;
        for limit in [None,Some(0),Some(expected.saturating_sub(1)),Some(expected),Some(usize::MAX)]{
            trace(limit,false,&events);
        }
    }
    for stale in [false,true]{
        let mut events=vec![(0,23,b),(0,0,a),(0,1,b),(0,2,b),(0,3,a),list];
        events.extend([(0,1,a),(0,2,a),list,(1,2,a),(1,0,b),(1,3,b),list,(0,0,b),see,list]);
        trace(None,stale,&events);
    }
    // A containment boundary on each axis and the next outward value.
    for axis in [V::X,V::Y,V::Z]{
        let edge=V::splat(1.05);
        let step=axis*(1.05_f32.next_up()-1.05);
        let wide=Aabb{min:-edge,max:edge};
        let bump=Aabb{min:-edge-step,max:edge};
        let more=Aabb{min:-edge,max:edge+step};
        for x in [bump,more]{
            trace(None,false,&[(0,7,a),(0,7,wide),(2,0,x),(0,7,x),see,list]);
        }
    }
    for seed in 1..=26u32{
        let mut state=seed;
        let mut draw=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223);state>>8};
        let mut events=vec![];
        for i in 0..24{
            let x=match seed%4{0=>i as f32,1=> -(i as f32),2=>(i%3) as f32,_=>(draw()%32) as f32-16.};
            events.push((0,i,area(x,(draw()%5) as f32,0.,1.)));
        }
        events.extend([see,list]);
        for i in 0..36{
            let op=match i%9{2|7=>1,4|6=>3,8=>2,_=>0};
            let id=draw()%24;
            let mut coord=||((draw()%41) as f32-20.)*0.25;
            let bound=area(coord(),coord(),coord(),(draw()%6) as f32*0.5);
            events.push((op,id,bound));
        }
        events.extend([see,list]);
        trace(if seed%3==0{Some((seed%7) as usize)}else{None},false,&events);
    }
}
