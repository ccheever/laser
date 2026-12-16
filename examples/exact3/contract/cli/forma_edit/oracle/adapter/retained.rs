// The provider payloads cannot cross the ABI. Keep them pinned while K
// owns the offer, checked slot, reuse, stale, path and scan decisions.
pub(crate) struct RetentionState {
    offered: Option<Kept>,
    kept: Option<Kept>,
    control: [u32;9],
    paths: Vec<PathBuf>,
    pub(crate) stop: StopMode,
    pub(crate) offered_scan: Option<contract_lower::DesignScan>,
    pub(crate) capture: LowerCapture,
}
impl RetentionState {
    fn step(&mut self,action:u32,[a,b,c,d]:[u32;4])->u32{
        assert_eq!(crate::fe::cli_fe_retain(action,a,b,c,d,&mut self.control),Ok(9));
        self.control[6]
    }
    pub(crate) fn new(offered:Option<Kept>,stop:StopMode)->Self{
        let available=offered.is_some() as u32;
        let mut s=Self{offered,kept:None,control:[0;9],paths:vec![],stop,offered_scan:None,capture:LowerCapture::default()};
        s.step(0,[available,0,0,0]);
        s
    }
    pub(crate) fn reuse(&mut self,file:&File,strings:&Option<Arc<Strings>>,mapped:bool)->Option<(Types,Expanded)>{
        let old=self.offered.as_ref()?;
        let parses=file.design.iter().chain(&file.package_designs).all(|d|exact_forma::parse(&d.text).is_ok());
        let args=[u32::from(old.file!=cleared(file)),u32::from(old.strings!=*strings),
                  old.mapped as u32,mapped as u32+2*u32::from(!parses)];
        if self.step(1,args)==0{return None}
        let row=self.offered.take().unwrap();
        self.offered_scan=row.scan;
        Some((row.types,row.expanded))
    }
    pub(crate) fn keep(&mut self,file:&File,strings:&Option<Arc<Strings>>,mapped:bool,checked:contract_types::Checked<'_>){
        if self.step(2,[0,0,mapped as u32,0])==1{
            self.kept=Some(Kept{file:cleared(file),strings:strings.clone(),mapped,
                types:checked.types,expanded:checked.expanded,scan:self.capture.design_scan.take()});
        }
    }
    pub(crate) fn verify(&mut self,fresh:(&Types,&Expanded),reused:(&Types,&Expanded))->bool{
        let valid=self.step(3,[0,u32::from(format!("{:?}",fresh.0)!=format!("{:?}",reused.0)),0,u32::from(fresh.1!=reused.1)]);
        if self.control[4]==u32::MAX {self.offered_scan=None}
        valid!=0
    }
    pub(crate) fn refused_fresh(&mut self){self.step(4,[0;4]);}
    pub(crate) fn keep_paths(&mut self,paths:&[PathBuf]){
        if self.step(5,[1,0,0,0])!=0{self.paths=paths.to_vec()}
    }
}
