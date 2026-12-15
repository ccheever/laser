        let sleep_inputs=b.iter().enumerate().map(|(i,v)|k::P2RestBody{
            root:roots[i].try_into().unwrap(),kind:v.rigid.motion_kind.into(),mode:v.rigid.ccd_mode.into(),
            wake:v.wake as u32,target:v.target.is_some() as u32,px:v.prescribed_linear.x,py:v.prescribed_linear.y,
            vx:v.v.x,vy:v.v.y,spin:v.spin,ticks:v.saved.quiet_ticks.into(),flags:v.saved.flags.into(),
            sx:v.saved.linear[0],sy:v.saved.linear[1],angular:v.saved.angular
        }).collect::<Vec<_>>();
        let edges=self.rows.iter().map(|r| k::P2Edge{a:r.ids[0].try_into().unwrap(),
            b:r.ids[1].try_into().unwrap()}).collect::<Vec<_>>();
        #[cfg(test)]
        let controls={
            use crate::support_tests::SupportFault;
            let fault=&self.ccd.fault;
            (*fault==SupportFault::NeverQuiet || (self.ccd.clamped>0 && *fault==SupportFault::ResetOnClamp),
            *fault==SupportFault::KeepVelocity)
        };
        #[cfg(not(test))]
        let controls=(false,false);
        let mut saved=vec![0;b.len()*5];
        let status=k::p2_sleep(&sleep_inputs,&edges,c.linear_sleep_speed,c.angular_sleep_speed,
            c.quiet_ticks,controls.0,controls.1,&mut saved).unwrap();
        assert!(!matches!(status,1|2));
        for (i,(b,x)) in b.iter_mut().zip(saved.chunks_exact(5)).enumerate() {
            valid(status!=i as u32+3,"nonfinite scalar")?;
            b.saved.quiet_ticks=x[0] as u16;
            b.saved.flags=x[1] as u16;
            #[cfg(test)]
            if b.dynamic() && x[1]!=0 && self.ccd.fault==crate::support_tests::SupportFault::ExtraDrift {
                b.drift(h)?;
            }
            b.saved.linear=[f32::from_bits(x[2]),f32::from_bits(x[3])];
            b.saved.angular=f32::from_bits(x[4]);
            b.pose=planar(b.target.unwrap_or(b.pose))?;
        }
