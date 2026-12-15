// Independent roots, contact labels, distant buckets and equal prefixes
// drive the actual Rust ordering and grouping on both allocation paths.
pub(super) fn probe_arrange(generated:bool){
    let mut seed=0x928ca13fu32;
    let mut rand=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
    for sample in 0..if generated {2048}else{56} {
        // Reverse only one field of the comparison key. Force the
        // comparison path with no counting room.
        let key_case=!generated && sample>=48;
        let n=if key_case {8}else if generated {rand() as usize%97}else{[1,2,3,4,5,6,8,9,16,24,32,7][sample%12]};
        let size=if key_case {10}else if generated {2+rand() as usize%90}else{[2,4,6,8,8,8,16,9,17,24,33,9][sample%12]};
        let mut s=SolverScratch::default();
        s.bodies=vec![Body::default();size];
        let mut kinds=vec![];
        for (i,v) in s.bodies.iter_mut().enumerate() {
            v.rigid.motion_kind=if key_case {2}else if generated {(rand()%3) as u8}else if sample%3==1 && i==0 {1}else{2};
            kinds.push(v.rigid.motion_kind);
        }
        let mut rows=vec![];
        for i in 0..n {
            let mut a=(i*2)%size;
            let mut b=(i*2+1)%size;
            if generated {a=rand() as usize%size;b=rand() as usize%size;}
            if sample%6==0 {a=0;}
            if sample%5==0 {std::mem::swap(&mut a,&mut b);}
            let joint=if key_case {sample>=54}else{sample%4==1 && i>=n/2};
            let bucket=if key_case {0}else{match sample%8 {
                0=>0,
                2=>if i==0 {i32::MIN}else{i32::MAX},
                3=>if i==0 {-2048}else{2047},
                4=>if i==0 {-2048}else{2048},
                _=>rand() as i32%7,
            }};
            let mut r=Row{ids:[a,b],bucket,..Default::default()};
            if joint {r.joint=Some(EntityKey{index:(n-i) as u32,generation:1}.to_entity());}
            let mut parts=[0u32;6];
            if sample%4==1 || sample%5==2 {
                let m=parts.len();
                parts[(sample/2)%m]=rand()%5;
            }else{parts[0]=i as u32;}
            if key_case {
                parts=[0;6];
                if sample<54 {parts[sample-48]=(n-i) as u32;}
                if sample==55 {r.joint=Some(EntityKey{index:1,generation:(n-i) as u32}.to_entity());}
            }
            let k=&mut r.key;
            [k.low.index,k.low.generation,k.high.index,k.high.generation,k.low_subshape,k.high_subshape]=parts;
            let e=r.joint.map(EntityKey::from_entity).unwrap_or_default();
            rows.push([a as u32,b as u32,bucket as u32,parts[0],parts[1],parts[2],parts[3],
                parts[4],parts[5],joint as u32,e.index,e.generation]);
            s.rows.push(r);
        }
        let mut sweeps=vec![];
        if key_case || sample%3==2 {for i in 1..size{sweeps.push([i,i-1]);}}
        let arms=match sample%13 {
            1=>vec![0.,-0.,f32::NAN],
            2=>vec![0.,f32::from_bits(1)],
            5=>vec![f32::NEG_INFINITY],
            8=>vec![f32::INFINITY],
            _=>vec![],
        };
        s.rolls=arms.iter().map(|&arm|Roll{arm,spent:0.}).collect();
        let arms=arms.into_iter().map(f32::to_bits).collect::<Vec<_>>();
        let roots=&mut s.roots;
        roots.extend(0..size);
        for [a,z] in s.rows.iter().map(|r|r.ids).chain(sweeps.iter().copied()){
            if s.bodies[a].dynamic() && s.bodies[z].dynamic(){
                let [x,y]=[a,z].map(|i|root(roots,i));
                roots[x.max(y)]=x.min(y);
            }
        }
        for i in 0..size{ roots[i]=root(roots,i); }
        let sweeps=sweeps.into_iter().flatten().collect::<Vec<_>>();
        let room=if key_case {0}else{match sample%7 {1=>0,3=>wide_bytes(n,size),5=>wide_bytes(n,size)-1,_=>u64::MAX}};
        let charge=s.order_rows(room);
        let wide=s.arrange(room-charge);
        let packs=s.groups.iter().filter(|g|g.lanes).count();
        let result=words!(0u32,charge,wide,s.groups.len() as u32,packs as u32,s.batches.work());
        let mut groups=vec![];
        for g in &s.groups{
            groups.extend([g.len as u32,if g.lanes {g.pack}else{u32::MAX}]);
            groups.extend(g.rows().iter().map(|&i|i as u32));
            groups.extend(std::iter::repeat_n(0,4-g.rows().len()));
        }
        println!(r#"["arrange",[{rows:?},{sweeps:?},{kinds:?},{arms:?},{room},false,{size},{n},{}],[{result:?},{:?},{:?},{groups:?}]]"#,
            n*6,s.roots,s.sequence);
    }
}
