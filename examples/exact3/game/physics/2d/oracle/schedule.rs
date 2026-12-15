pub(super) fn probe_schedule(){
    for n in [0,1,2,3,4,5,7,8,9,16,28] {
        for mode in 0..9 {
            let mut s=SolverScratch::default();
            let size=2*n+3;
            let dynamic:Vec<_>=(0..size).map(|i|u32::from(i!=0)).collect();
            for &d in &dynamic{
                let mut b=Body::default();
                b.rigid.motion_kind=(2*d) as u8;
                s.bodies.push(b);
            }
            let mut rows=Vec::new();
            for i in 0..n{
                let a=if mode==0 || mode==8 {0}else{2*i+1};
                let b=if mode==2 && i%2==1 {2*i}else{2*i+2};
                let joint=mode==3 && i>=n/2;
                let bucket=if mode==4 {if i%2==1 {i32::MIN}else{i32::MAX}} else {((i*7)%3) as i32-1};
                let mut row=Row{ids:[a,b],bucket,..Default::default()};
                row.key.low.index=i as u32;
                row.key.high.index=100;
                row.key.high_subshape=(n-i) as u32;
                if joint{row.joint=Some(EntityKey{index:(n-i) as u32,generation:1}.to_entity());}
                let e=row.joint.map(EntityKey::from_entity).unwrap_or_default();
                rows.extend([a as u32,b as u32,bucket as u32,i as u32,0,100,0,0,(n-i) as u32,joint as u32,e.index,e.generation]);
                s.rows.push(row);
            }
            let edges:Vec<_>=if mode==1 || mode==3 {(1..size-1).map(|i|[i,i+1]).collect()}else{vec![]};
            let sweeps:Vec<_>=edges.iter().flatten().map(|v|*v as u32).collect();
            let rolls=mode==6;
            if rolls {s.rolls.push(Roll{arm:1.,spent:0.});}
            let room=match mode {5=>0,7=>wide_bytes(n,size),8=>wide_bytes(n,size)+4,_=>u64::MAX};
            let roots=&mut s.roots;
            let b=&s.bodies;
            let contacts=s.rows.iter().map(|r|r.ids);
            roots.extend(0..b.len());
            for [a,z] in contacts.chain(edges){
                if b[a].dynamic() && b[z].dynamic(){
                    let [x,y]=[a,z].map(|i|root(roots,i));
                    roots[x.max(y)]=x.min(y);
                }
            }
            for i in 0..b.len(){ roots[i]=root(roots,i); }
            let charge=s.order_rows(room);
            let wide=s.arrange(room-charge);
            let packs=s.groups.iter().filter(|g|g.lanes).count();
            let result=words!(0u32,charge,wide,s.groups.len() as u32,packs as u32,s.batches.work());
            let mut groups=Vec::new();
            for g in &s.groups{
                groups.extend([g.len as u32,if g.lanes {g.pack}else{u32::MAX}]);
                groups.extend(g.rows().iter().map(|&i|i as u32));
                groups.extend(std::iter::repeat_n(0,4-g.rows().len()));
            }
            let k=n*12;
            let scratch=if rolls && n==1 {1}else{size+n+8};
            let batches=2*n+4;
            let words=6*n;
            println!(r#"["schedule",[{rows:?},{sweeps:?},{dynamic:?},{room},false,{rolls},{size},{k},{k},{scratch},{batches},{n},{words}],[{result:?},{:?},{:?},{groups:?}]]"#,s.roots,s.sequence);
        }
    }
}
