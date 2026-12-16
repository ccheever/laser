        use crate::kv::{GcTick, GcSize, GcRect, GcSettings, GcRigTick};
        if self.kept.slot.0.kind != 0 {
            return self.kept.closed_shot(&at,self.scale,read.revision().0,self.anchor_revision.token);
        }
        let s=at.settings;
        #[cfg(debug_assertions)]
        let (prove_present,prove_scratch)=(s.prove_present,s.prove_scratch);
        #[cfg(not(debug_assertions))]
        let (prove_present,prove_scratch)=(false,false);
        let input=GcRigTick {
            tick:GcTick{value:at.tick.0},
            size:GcSize{width:at.size.width,height:at.size.height},
            safe:GcRect{x:at.safe.x,y:at.safe.y,width:at.safe.width,height:at.safe.height},
            settings:GcSettings{reduced_motion:s.reduced_motion,increased_contrast:s.increased_contrast,
                dark:s.dark,prove_present,prove_scratch},
        };
        let mut clock=self.kept.clock;
        let mut key=self.kept.key;
        let action=crate::kv::gc_views_live_project(&mut clock,&mut key,&input,self.scale,
            read.revision().0,crate::kv::gc_anchorkey_same(self.kept.key_anchor,self.anchor_revision).unwrap(),self.kept.shot.is_some()).unwrap();
        let held=|shot:Shot| Shot {moving:shot.moving && !clock.collapsed,..shot};
        let rig=self.kept.rig.as_mut()?;
        let mut shot=match action {
            0=>return None,
            2=>{
                self.kept.clock=clock;
                self.kept.key=key;
                self.kept.key_anchor=self.anchor_revision.clone();
                return self.kept.shot.map(held);
            }
            3=>rig.reframe_shot(read,&at,self.kept.shot?),
            1=>{
