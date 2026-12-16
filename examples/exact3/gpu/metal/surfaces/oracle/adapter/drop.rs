        let tag=self.pacing_tag();
        let mut action=gm_surfaces::gm_surface_detach(tag,false,false).unwrap();
        let mut loan=Some(claim);
        if action==2 {
            let pacing::Paced::Stopping(pacer,_)=&self.pacing else { unreachable!() };
            let returned=pacer.orphan(loan.take().unwrap());
            let detached=returned.as_ref().is_some_and(|r|r.1);
            loan=returned.map(|r|r.0);
            action=gm_surfaces::gm_surface_detach(tag,true,detached).unwrap();
        }
        if action==1 {
            let _=self.layer.release_claim(&loan.unwrap());
        }
    }
}
