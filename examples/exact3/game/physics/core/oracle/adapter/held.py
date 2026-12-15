from .settings import replace
def overlay(src):
    p=src/'tier_sweep_paths.rs'
    code=replace(p.read_text(),'fn release_cluster(','''
        f[i].clamped=false;
        f[i].at=at;
        let mut slots=[0;12];
        let mut used=f[i].plane_count;
        for (s,&(v,k)) in f[i].planes[..used].iter().enumerate(){
            let n=pc_v(v);
            slots[4*s..4*s+4].copy_from_slice(&[u32::try_from(k).unwrap(),n.x.to_bits(),n.y.to_bits(),n.z.to_bits()]);
        }
        for (j,other) in f.iter().enumerate(){
            for &(n,k) in &other.planes[..other.plane_count]{
                used=pc_abi::pc_incident(u32::try_from(i).unwrap(),u32::try_from(j).unwrap(),u32::try_from(k).unwrap(),u32::try_from(used).unwrap(),pc_v(n),&mut slots).unwrap() as usize;
            }
        }
        for (s,r) in slots[..used*4].chunks_exact(4).enumerate(){
            let [x,y,z]=[r[1],r[2],r[3]].map(f32::from_bits);
            f[i].planes[s]=(pc_vec(pc_abi::GMV3{x,y,z}),r[0] as usize);
        }
        f[i].plane_count=used;''')
    a=code.index('        let rate = f64::from(rate)')
    b=code.index('\n    }',a)
    code=code[:a]+'''        let mut bits=[0];
        let bound=match pc_abi::pc_sweep_domain(coordinate,support,rate,h,radius,&mut bits).unwrap(){
            0=>return Ok(()),1=>SweepBound::Coordinate,2=>SweepBound::SupportCoordinate,
            3=>SweepBound::Rate,4=>SweepBound::SolidRadius,_=>unreachable!(),
        };
        Err(StepError::SweepDomain{body:self.id,bound,value_bits:bits[0]})'''+code[b:]
    code=replace(code,'fn refuse(','''
        let key=|e:EntityKey|u64::from(e.index)<<32|u64::from(e.generation);
        let view=|k:u64|EntityKey{index:(k>>32)as u32,generation:k as u32};
        let [a,z]=ids.map(|i|key(b[i].id));
        let [l,r]=ids.map(|i|{
            let f=&flight[i];
            let j=pc_abi::pc_path_source(i as u64,f.carrier.map_or(u64::MAX,|c|c.0 as u64),f.fixed_by.map_or(u64::MAX,|k|k as u64)).unwrap();
            key(b[j as usize].id)
        });
        let e=pc_abi::pc_path_refusal(a,z,l,r).unwrap();
        let contact=Pair{low:view(e.low),high:view(e.high)};
        Err(match e.tag{
            1=>StepError::Invalid("pair endpoints"),
            4=>StepError::IncompatiblePrescribedPaths(contact),
            5=>StepError::PrescribedSqueeze{contact,sources:[view(e.left_source),view(e.right_source)]},
            _=>unreachable!()
        })''')
    p.write_text(code)
    p=src/'tier_sweep_paths_clamp.rs'
    code=p.read_text().replace('use super::super::*;','use super::super::*;use super::{pc_v,pc_vec};')
    code=code.replace('b[i].moving_prescription() || f[i].carrier.is_some()', '!pc_abi::pc_clamp_eligible(b[i].moving_prescription(),f[i].carrier.is_some()).unwrap()')
    code=replace(code,'let inverse = |i: usize|','pc_abi::pc_clamp_inverse(b[i].dynamic(),f[i].clamped,b[i].mass.inv_mass).unwrap()')
    code=replace(code,'let mut speed = |i: usize|',"""
        match pc_abi::pc_clamp_speed(f[i].carrier.is_some(),f[i].clamped).unwrap(){
            0=>Some(b[i].v),1=>carried(i),2=>Some(V::ZERO),_=>unreachable!()
        }""")
    a=code.index('    let mass = (n * inv')
    b=code.index('ids.into_iter().enumerate().all',a)
    code=code[:a]+'''
    let mut pair=[0;6];
    let status=pc_abi::pc_clamp_pair(pc_v(v[0]),pc_v(v[1]),pc_v(n),inv[0],inv[1],&mut pair).unwrap();
    if status==2{return None;}
    let first=[0,3].map(|i|{
        let [x,y,z]=[pair[i],pair[i+1],pair[i+2]].map(f32::from_bits);
        pc_vec(pc_abi::GMV3{x,y,z})
    });
    if status==0 && '''+code[b:]
    code=code.replace('axis.dot(first[end] - other) <= 0.', 'pc_abi::pc_plane_admits(pc_v(axis),pc_v(first[end]),pc_v(other)).unwrap()')
    code=code.replace('f.clamped && f.projected && f.carrier.is_none()', 'pc_abi::pc_holds(pc_flags(f)).unwrap()')
    code+='''\nfn pc_flags(f:&Flight)->u32{u32::from(f.clamped)*2+u32::from(f.projected)*4+u32::from(f.carrier.is_some())*8}\n'''
    a=code.index('        let Loads {')
    b=code.index('            if !planes.is_empty()',a)
    code=code[:a]+'''
        let flags=self.flight.iter().zip(b.iter()).map(|(f,v)|pc_flags(f)+u32::from(v.dynamic())+16*u32::from(v.moving_prescription())).collect::<Vec<_>>();
        let mut edges=vec![0;4*rows.len()];
        for at in (0..rows.len()).rev(){
            let k=order(at);let [a,b]=rows[k].ids;
            edges[4*at..4*at+4].copy_from_slice(&[u32::try_from(a).unwrap(),u32::try_from(b).unwrap(),u32::try_from(k).unwrap(),u32::from(loaded(k))]);
        }
        let mut work=vec![0;3*b.len()+2*rows.len()];
        let mut ids=vec![0;b.len()];
        let mut contacts=vec![0;3*rows.len()];
        assert!(pc_abi::pc_held_init(&flags,&edges,&mut work).unwrap());
        let roots=&mut self.loads.roots;
        let planes=&mut self.loads.planes;
        for start in 0..flags.len(){
            let counts=pc_abi::pc_held_component(u32::try_from(start).unwrap(),&flags,&edges,&mut work,&mut ids,&mut contacts).unwrap();
            if counts==0{continue;}
            roots.clear();
            roots.extend(ids[..(counts>>32) as usize].iter().map(|&v|v as usize));
            planes.clear();
            planes.extend(contacts[..(counts as u32 as usize)*3].chunks_exact(3).map(|r|Plane{
                ends:[r[0] as usize,r[1] as usize],normal:wide_vector(rows[r[2] as usize].n)
            }));
'''+code[b:]
    p.write_text(code)
