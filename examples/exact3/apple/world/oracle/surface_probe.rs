// Drive the actual refresh_surface and record bodies without a GPU. Only
// the foreign guest and its callbacks are replaced by fixed input sources.
struct ProbeGuest;
impl ProbeGuest {
    fn take_haptics(&mut self) -> Vec<crate::WorldHaptic> { Vec::new() }
    fn session(&self) -> &Self { self }
    fn sim(&self) -> Option<&Self> { Some(self) }
    fn record(&mut self,_:&mut String) -> Result<RecordAnswer,Refusal> { unreachable!() }
}
struct ProbeSurface;
impl ProbeSurface {
    fn record(&mut self,_:&ProbeGuest) -> Option<String> { Some("[1]".into()) }
    fn anchors(&mut self,_:&ProbeGuest,_:[f64;2]) -> Vec<WorldAnchor> { Vec::new() }
    fn take_haptics(&mut self,_:&ProbeGuest) -> Vec<crate::WorldHaptic> {
        (0..42).map(|_| crate::WorldHaptic {
            kind:crate::HAPTIC_IMPACT_LIGHT, intensity:1., sharpness:0.,
        }).collect()
    }
}
struct ProbeWorld {
    inner: ProbeGuest,
    sides: Sides,
    surface: Option<ProbeSurface>,
    viewport: crate::k::AwViewport,
    last_anchors: Vec<WorldAnchor>,
    pending_record: Option<String>,
    publication: crate::k::AwPublication,
}
impl ProbeWorld {
    fn new() -> Self {
        Self {inner:ProbeGuest, sides:Sides::new(std::sync::Arc::new(||{})),
              surface:Some(ProbeSurface), viewport:Default::default(),
              last_anchors:Vec::new(), pending_record:None, publication:Default::default()}
    }
    /* REFRESH */
    /* RECORD */
}
