use super::*;
fn emit(w:Vec<u32>){
    print!("order ");
    for x in w{for byte in x.to_le_bytes(){print!("{byte:02x}");}}
    println!();
}
fn case(seed:usize){
    let mut state=SolverScratch::default();
    let m=2+seed%15;
    let n=seed%33;
    let extra=(seed/3)%5;
    // Independent pairs fill one batch. Alternate partial tails with
    // full four-row groups and put the counting budget on its exact limit.
    let raw=seed>=272;
    let cutoff_case=(256..272).contains(&seed);
    let (m,n,extra)=if cutoff_case{(16,1+seed%8,0)}else{(m,n,extra)};
    let mut w=vec![m as _,n as _,(extra as u32)+if raw{8}else{0}];
    for j in 0..m{
        let mut b=Body::default();
        b.rigid.motion_kind=if cutoff_case || seed%4==0 || (j+seed)%3!=1{2}else{0};
        if raw {
            b.rigid.motion_kind=((seed+j)%3) as u8;
            b.id.index=(j%3) as u32;
            b.id.generation=(j%2) as u32;
            w.push(b.rigid.motion_kind.into());
        } else {
            w.push(b.dynamic() as _);
        }
        state.gather(&b);
    }
    for j in 0..n{
        let a=(2*j+seed)%m;
        let b=(a+1+j%m.max(2)%(m-1))%m;
        let (a,b)=if cutoff_case{(2*j,2*j+1)}else{(a,b)};
        let joint=if (if cutoff_case{seed>=264}else{seed%3==1}) && j>=n/2{Some(Entity{index:(n-j) as _,generation:(seed+1) as _})}else{None};
        let key=ManifoldKey{low:EntityKey{index:(j/8) as _,generation:(j%8/4) as _},
            high:EntityKey{index:(32+j%4/2) as _,generation:(j%2) as _},
            low_subshape:(j%3) as _,high_subshape:0};
        let bucket=match seed%11{
            0=>0,1=>if j==0{i32::MIN}else{i32::MAX},2=>if j==0{0}else{4095},3=>if j==0{0}else{4096},
            _=>((j*17+seed)%9) as i32-4
        };
        let bucket=if cutoff_case{0}else{bucket};
        let r=Row{ids:[a,b],key,bucket,joint,..Default::default()};
        let e=joint.map(EntityKey::from_entity).unwrap_or_default();
        w.extend([a as u32,b as _,joint.is_some() as _,bucket as _,key.low.index,key.low.generation,key.high.index,key.high.generation,
            key.low_subshape,key.high_subshape,e.index,e.generation]);
        state.rows.push(r)
    }
    for j in 0..extra{
        let ids=[(seed+2*j)%m,(seed+2*j+1)%m];
        w.extend(ids.map(|x|x as u32));
        state.ccd.sweeps.push((ManifoldKey::default(),ids,0.,V::ZERO,ccd::Support::Open));
    }
    // ISLANDS
    let arm=if !cutoff_case && seed%7==0{1.0f32}else{0.};
    if n>0{state.rolls.push(Roll{arm,..Default::default()});}
    let room=[0,16,128,512,16384,1<<24][(seed/2)%6];
    let bytes=wide_bytes(n,m);
    let cutoff=n as u64*WIDE_ROW_BYTES+m as u64*WIDE_BODY_BYTES+WIDE_STEP_BYTES;
    let budget=match (seed/4)%4{0=>0,1=>cutoff-1,2=>cutoff,_=>1<<24};
    let room=if cutoff_case{if n==1{4}else{(4*m+8*n) as u64}}else{room};
    let budget=if cutoff_case{cutoff}else{budget};
    let charged=state.order_rows(room);
    let wide=state.arrange(budget);
    w.extend([arm.to_bits(),room as _,budget as _,bytes as _,charged as _,wide as _,state.batch_setups as _]);
    w.extend(state.roots.iter().map(|&x|x as u32));
    w.extend(state.sequence.iter().map(|&x|x as u32));
    w.push(state.groups.len() as _);
    for g in state.groups{
        w.extend([g.len as _,g.pack,g.lanes as _]);
        w.extend(g.rows().iter().map(|&x|x as u32));
    }
    emit(w)
}
pub fn run(){for seed in 0..304{case(seed);}}
