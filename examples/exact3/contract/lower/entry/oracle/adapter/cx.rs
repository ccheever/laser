impl LowerCx {
    pub(crate) fn from_options(options: LowerOptions) -> Self {
        let mut dst = [0; 5];
        let stop = options.stop.map_or(u32::MAX, |s| s as u32);
        let scan = options.offered_design_scan.as_ref().map_or(u32::MAX, |_| 1);
        assert_eq!(cl_ffi::cl_cx_open(1,stop,scan,options.keep_design_scan,
                    options.observe_icon_paths,&mut dst).unwrap(),0);
        let modes = [StopMode::RetentionOnly, StopMode::BeforeView, StopMode::FirstRefusal];
        Self {
            icon_paths: (dst[4] != u32::MAX).then(Default::default),
            declared_views: match dst[0] { 1=>options.declared_views,_=>unreachable!() },
            stop: modes.get(dst[1] as usize).copied(),
            keep_design_scan: dst[2] != 0,
            design_scan: match dst[3] { u32::MAX=>None,1=>options.offered_design_scan,_=>unreachable!() },
            ..Self::default()
        }
    }

    fn stops(&self) -> u32 {
        cl_ffi::cl_cx_stops(self.stop.map_or(u32::MAX, |s| s as u32)).unwrap()
    }
    pub(crate) fn stops_at_retention(&self) -> bool { self.stops() & 1 != 0 }
    pub(crate) fn stops_at_refusal(&self) -> bool { self.stops() & 2 != 0 }
    pub(crate) fn stops_before_view(&self) -> bool { self.stops() & 4 != 0 }

    pub(crate) fn take_capture(&mut self) -> LowerCapture {
        let mut state = [self.icon_paths.as_ref().map_or(u32::MAX, |_| 1),
            self.retention.as_ref().map_or(u32::MAX, |_| 2), 3, 4, 5,
            self.design_scan.as_ref().map_or(u32::MAX, |_| 6)];
        let mut out = [0;6];
        assert_eq!(cl_ffi::cl_cx_drain(&mut state,&mut out).unwrap(),0);
        assert_eq!(state,[u32::MAX,u32::MAX,0,0,0,u32::MAX]);
        LowerCapture {
            icon_paths: match out[0] { 0=>Vec::new(),1=>self.icon_paths.take().unwrap().paths(),_=>unreachable!() },
            retention: match out[1] { u32::MAX=>None,2=>self.retention.take(),_=>unreachable!() },
            synthetic_candidates: match out[2] { 3=>std::mem::take(&mut self.candidates).candidates(),_=>unreachable!() },
            rows: match out[3] { 4=>std::mem::take(&mut self.rows),_=>unreachable!() },
            left: match out[4] { 5=>std::mem::take(&mut self.left),_=>unreachable!() },
            design_scan: match out[5] { u32::MAX=>None,6=>self.design_scan.take(),_=>unreachable!() },
        }
    }
}
