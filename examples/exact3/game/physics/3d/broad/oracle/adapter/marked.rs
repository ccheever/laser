    fn sample_joint(index:u32,value:Option<(Entity,Joint3D)>)->kp::P3JointSample {
        let row=joint_input(index,value);
        let j=value.map(|p|p.1).unwrap_or_default();
        let [[ax,ay,az],[bx,by,bz]]=j.anchors;
        kp::P3JointSample{row,ax,ay,az,bx,by,bz,rest:j.rest_length,hertz:j.hertz,damping:j.damping_ratio}
    }
    fn read_joint(w:&World,marks:&engine::Marks<'_>,index:u32)->Option<(Entity,Joint3D)>{
        let e=marks.entity(index)?;
        w.get::<Joint3D>(e).map(|j|(e,*j))
    }
    pub(super) fn changed_joints(&self,w:&World,marks:&engine::Marks<'_>,ids:impl Iterator<Item=u32>,out:&mut Vec<u32>){
        #[cfg(test)]
        let seed=self.unchanged_seed.map_or(0,|x|1+u32::from(x));
        #[cfg(not(test))]
        let seed=0;
        let marked:Vec<_>=ids.map(|id|Self::sample_joint(id,Self::read_joint(w,marks,id))).collect();
        if marked.is_empty(){return;}
        let before:Vec<_>=self.known.iter().map(|&r|Self::sample_joint(0,Some(r))).collect();
        let mut result=vec![0;marked.len()];
        let n=kp::p3_broad_joint_changes(self.rows_current,seed,&before,&marked,
            before.len().try_into().unwrap(),marked.len().try_into().unwrap(),&mut result).unwrap();
        out.extend_from_slice(&result[..n as usize]);
    }
    pub(super) fn joint_owed(&self,w:&World,marks:&engine::Marks<'_>,old:&mut Vec<u32>){
        let rows:Vec<_>=self.known.iter().map(|&r|joint_input(0,Some(r))).collect();
        let inputs:Vec<_>=old.iter().map(|&id|joint_input(id,Self::read_joint(w,marks,id))).collect();
        let mut out=vec![0;4*inputs.len()];
        let n=kp::p3_broad_joint_owed(&rows,&inputs,rows.len().try_into().unwrap(),
            inputs.len().try_into().unwrap(),&mut out).unwrap();
        old.extend_from_slice(&out[..n as usize]);
    }
