impl Walk for () {
    fn prepare(&mut self, _: &World, _: &Derived) {
        assert!(!group_bridge::p3_walk_plan(false,true,false,false,0).unwrap().load_grids);
    }
    fn active(&mut self,_:Pair,a:&Proxy,b:&Proxy,_:f32,active:bool)->impl Iterator<Item=(usize,usize)>{
        let plan=group_bridge::p3_walk_plan(false,false,false,active,0).unwrap();
        all_parts(a,b,plan.full_product)
    }
    fn cold(&mut self,_:&Derived,_:Pair,at:(usize,usize),_:f32)->Option<(usize,usize)>{
        walk_result(group_bridge::p3_walk_cold(at.0 as u64,at.1 as u64).unwrap())
    }
    fn record(&mut self,_:&[(u32,exact_game_spatial::Aabb)]){
        assert!(!group_bridge::p3_walk_plan(false,false,true,false,0).unwrap().record_paths);
    }
    fn rediscovered(&mut self,_:Pair,_:&Derived,_:f32,_:&[Sweep])->Option<bool>{
        match group_bridge::p3_walk_rediscovered().unwrap(){
            0=>None,1=>Some(false),2=>Some(true),_=>unreachable!()
        }
    }
}
fn walk_result(item:group_bridge::P3WalkItem)->Option<(usize,usize)>{
    item.present.then_some((item.i as usize,item.j as usize))
}
pub(crate) fn all_parts(a:&Proxy,b:&Proxy,active:bool)->impl Iterator<Item=(usize,usize)>{
    let mut cursor=group_bridge::p3_ordinary_walk(
        &geometry::k_frame(&a.placed),&geometry::k_frame(&b.placed),
        geometry::k_store(&a.placed),geometry::k_store(&b.placed),active).unwrap();
    std::iter::from_fn(move ||walk_result(group_bridge::p3_walk_next(&mut cursor).unwrap()))
}
