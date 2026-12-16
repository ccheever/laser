    #[cfg(test)]
    pub(super) fn reference_anchor(points: [f64;2]) -> WorldAnchor {
        use std::sync::Arc;
        let w=HostedWorld::new::<Counter>((),1,IDENTITY,Taps::default(),
            Arc::default(),Arc::default(),Arc::new(||{})).unwrap();
        Taps::default().anchors(&w.sim,points)[0]
    }
