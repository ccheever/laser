    fn copy_ids(dst:&mut Vec<u32>,source:&[u32],clear:bool) {
        let mut output=vec![0;source.len()];
        let n=kp::p3_refresh_copy(source,clear,&mut output).unwrap();
        assert!(n as usize<=output.len());
        dst.clear();
        dst.extend_from_slice(&output[..n as usize]);
    }
    fn filter_ids(dst:&mut Vec<u32>,edited:&[u32]) {
        let mut output=vec![0;dst.len()];
        let n=kp::p3_movers_retain(dst,edited,&mut output).unwrap();
        assert!(n as usize<=output.len());
        dst.clear();
        dst.extend_from_slice(&output[..n as usize]);
    }
    fn filter_holds(dst:&mut Vec<Entity>,edited:&[u32],rebuild:bool) {
        let source:Vec<_>=dst.iter().map(|e|u64::from(e.index)<<32|u64::from(e.generation)).collect();
        let mut output=vec![0;source.len()];
        let n=kp::p3_refresh_holds(&source,edited,rebuild,&mut output).unwrap();
        assert!(n as usize<=output.len());
        dst.clear();
        dst.extend(output[..n as usize].iter().map(|&v|
            EntityKey{index:(v>>32) as u32,generation:v as u32}.to_entity()));
    }
    fn unchanged_target(&self,w:&World,p:&Proxy,repair:bool,shapes:bool)->bool {
        #[cfg(test)]
        let wake=self.wake_holds;
        #[cfg(not(test))]
        let wake=false;
        let active=w.get::<KinematicTarget>(p.id.to_entity());
        kp::p3_refresh_hold(repair,shapes,wake,p.id==p.body.id,p.body.rigid.motion_kind as u32,
            p.body.target.is_some(),active.as_ref().map_or(0,|row|row.active as u32),
            &body::kp(active.map_or(Pose::IDENTITY,|row|row.pose)),&body::kp(p.body.pose)).unwrap()
    }
