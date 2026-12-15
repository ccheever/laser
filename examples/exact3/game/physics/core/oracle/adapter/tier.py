"""The two downstream solvers include the same paths from core/src."""
from .settings import replace
def overlay(src):
    p=src/'tier_sweep_paths_clamp.rs'
    code=p.read_text()
    code=code[:code.index('/// A binding plane expressed')]+code[code.index('pub(super) fn nearest('):]
    code=replace(code,'fn nearest(','''
        let input=origin.iter().flat_map(|p|p.0.map(f64::to_bits)).collect::<Vec<_>>();
        let rows=planes.iter().flat_map(|p|p.ends.map(|i|i as u64).into_iter().chain(p.normal.0.map(f64::to_bits))).collect::<Vec<_>>();
        let inv=inv.iter().map(|v|v.to_bits()).collect::<Vec<_>>();
        let size=pc_abi::pc_projection_words(inv.len().try_into().unwrap(),planes.len().try_into().unwrap()).unwrap();
        let mut scratch=vec![0;size as usize];
        let mut best=vec![0;input.len()];
        match pc_abi::pc_project(&input,&rows,&inv,&mut scratch,&mut best).unwrap(){
            0=>Some(best.chunks_exact(3).map(|c|wide::Point(<[u64;3]>::try_from(c).unwrap().map(f64::from_bits))).collect()),
            1=>None,_=>panic!("invalid projection buffers"),
        }''')
    p.write_text(code)
    p=src/'tier_sweep_paths.rs'
    code=p.read_text()
    code=code.replace('use super::*;', '''use super::*;
fn pc_v(v:V)->pc_abi::GMV3{let [x,y,z]=wide_vector(v).0.map(|v|v as f32);pc_abi::GMV3{x,y,z}}
fn pc_vec(v:pc_abi::GMV3)->V{narrow_vector(wide::Point([v.x.into(),v.y.into(),v.z.into()]))}
fn pc_sup(i:u32)->Support{
    match i{0=>Support::Open,1=>Support::Responded,2=>Support::Impact,3=>Support::Manifold,_=>unreachable!()}
}''',1)
    for name,expr in [
        ('can_recheck','pc_abi::pc_can_recheck(start,clock,next).unwrap()'),
        ('grant','pc_abi::pc_grant(clock,elapsed,endpoint).unwrap()'),
        ('at_gap','pc_sup(pc_abi::pc_at_gap(gap,slop).unwrap())'),
        ('respond','*self=pc_sup(pc_abi::pc_respond(*self as u32,struck).unwrap());'),
        ('responded','pc_abi::pc_responded(self as u32).unwrap()'),
        ('unstruck','pc_abi::pc_unstruck(self as u32).unwrap()'),
        ('strikes','pc_abi::pc_strikes(support as u32,normal_speed,config.linear_sleep_speed,config.restitution_threshold).unwrap()'),
        ('owes_impact','pc_abi::pc_owes_impact(normal_speed,moving,restitution,config.restitution_threshold).unwrap()'),
        ('straight_advance','''
            let [a,b]=roots.map(|(body,f,v,start,carry)|{
                let [x,y,z]=carry.unwrap_or_default().0;
                pc_abi::PcStraight{origin:pc_v(body.origin()),p:pc_v(body.p),offset:pc_v(body.centre_offset()),
                    clamped:f.clamped,swept:body.rigid.ccd_mode & !NO_SLEEP==CcdMode::SWEPT,target:body.target.is_some(),
                    velocity:pc_v(v),start:pc_v(start),carried:carry.is_some(),carry:pc_abi::PcPoint{x,y,z},at:f.at}
            });
            pc_abi::pc_straight_advance(&a,&b,pc_v(n),sigma,terminal,clock,elapsed,end).unwrap()''')]:
        code=replace(code,'fn '+name+'(',expr)
    code=code[:code.index('pub(super) struct ClosingFace')]+'''
pub(super) struct ClosingFace(pc_abi::PcClosingFace);
impl ClosingFace{
    pub(super) fn new()->Self{Self(pc_abi::pc_closing_new().unwrap())}
    pub(super) fn add(&mut self,speed:f32,arms:[V;2],touching:bool,share:bool){
        pc_abi::pc_closing_add(&mut self.0,speed,pc_v(arms[0]),pc_v(arms[1]),touching,share).unwrap();
    }
    pub(super) fn witness(&self,tolerance:f32)->Option<(f32,[V;2])>{
        let r=pc_abi::pc_closing_witness(&self.0,tolerance).unwrap();
        r.found.then(||(r.speed,[pc_vec(r.a),pc_vec(r.b)]))
    }
}
'''+code[code.index('/// Rotation and recovery'):]
    for fn in ['angular_span','drift_error']:
        prefix='let c=b.mass.local_centre;let centre=pc_abi::GMV3{x:c[0],y:c[1],z:c.get(2).copied().unwrap_or(0.)};'
        arguments='centre,rate,reach,h' if fn=='angular_span' else 'pc_v(b.origin()),centre,pc_v(b.centre_offset()),pc_v(linear),pc_v(n),b.rigid.ccd_mode & !NO_SLEEP==CcdMode::SWEPT,rate,reach,h'
        code=replace(code,'fn '+fn+'(',prefix+'pc_abi::pc_'+fn+'('+arguments+').unwrap()')
    p.write_text(code)
    p=src/'tier_query.rs'
    code=p.read_text().replace('budget == 0 || filter.layers == 0','pc_abi::pc_query_empty(budget as u64,filter.layers).unwrap()')
    code=code.replace('!full && !cap.reopened && index.since.is_some()','pc_abi::pc_query_current(full,cap.reopened,index.since.is_some()).unwrap()')
    code=code.replace('edited.binary_search(&id).is_err() && !p.bound.contains(&p.resting_bound(0.))','pc_abi::pc_query_outlying(true,edited.binary_search(&id).is_ok(),p.bound.contains(&p.resting_bound(0.))).unwrap()')
    code=code.replace('edited.binary_search(&id).is_err() && outlying.binary_search(&id).is_err()','pc_abi::pc_query_leaf(edited.binary_search(&id).is_ok(),outlying.binary_search(&id).is_ok()).unwrap()')
    code=code[:code.index('    if collider.on')]+'''
    let key=|id:EntityKey|u64::from(id.index)<<32|u64::from(id.generation);
    let mask=pc_abi::PcQueryFilter{layers:filter.layers,include_sensors:filter.include_sensors,has_except:filter.except.is_some(),except:filter.except.map(key).unwrap_or_default()};
    if !pc_abi::pc_query_visit(mask,key(p.id),key(p.body.id),collider.on,collider.sensor).unwrap(){return;}
'''+code[code.index('    let mut best:'):]
    code=code.replace('best.is_none_or(|best| hit.travel < best.travel)','pc_abi::pc_query_closer(best.is_some(),best.map_or(0.,|best|best.travel),hit.travel).unwrap()')
    for field,amount in [('refreshed','read.len() as u64'),('movers','1'),('candidates','1')]:
        name='work.counts.'+field
        code=code.replace(f'{name} += {amount};',f'{name}=pc_abi::pc_query_charge({name},{amount}).unwrap();')
    a=code.index('    if current {')
    b=code.index('        for &id',a)
    c=code.index('        query_leaves',b)
    d=code.index('        for id in outlying',c)
    e=code.index('    for p in &read',d)
    f=code.index('    Ok(hits)',e)
    code=code[:a]+"""
    let mut outlying = Vec::new();
    let mut cursor=0;
    loop{
        match pc_abi::pc_query_scan(current,cursor).unwrap(){
            1=>{"""+code[b:c]+"""
            }
            2=>{"""+code[c:d]+"""
            }
            3=>{"""+code[d:e].replace('in outlying {','in outlying.drain(..) {')+"""
            4=>{"""+code[e:f]+"""
            }
            0=>break,_=>unreachable!()
        }
        cursor+=1;
    }
"""+code[f:]
    p.write_text(code)
