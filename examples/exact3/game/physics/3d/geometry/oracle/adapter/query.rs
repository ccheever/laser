pub(crate) struct Frame(kg::P3MeshFrame);
fn point(p:kg::PcPoint)->Point{Point([p.x,p.y,p.z])}
fn kp(Point([x,y,z]):Point)->kg::PcPoint{kg::PcPoint{x,y,z}}
impl Frame {
    pub(crate) fn new(g:&Geometry,at:Pose)->Self{
        Self(kg::p3_query_frame(&k_frame(g),&k_pose(at)).unwrap())
    }
    pub(crate) fn place(&self,v:Point)->Point{point(kg::p3_query_place(&self.0,&kp(v)).unwrap())}
    pub(crate) fn reach(&self,h:Point)->Point{point(kg::p3_query_reach(&self.0,&kp(h)).unwrap())}
}
impl Geometry {
    pub(super) fn query_core(&self,at:Pose)->Convex{
        self.query_checked(at,false).unwrap()
    }
    fn query_checked(&self,at:Pose,cast:bool)->Result<Convex,StepError>{
        let (frame,s)=(k_frame(self),k_store(self));
        let meta=kg::p3_query_core(&frame,s).unwrap();
        let mut xyz=vec![0.;3*meta.vertices as usize];
        let faces=meta.faces as usize;
        let start=1+faces;
        let end=start+meta.corners as usize;
        let mut ids=vec![0;end+2*meta.edges as usize];
        assert!(kg::p3_query_fill(&frame,s,&k_pose(at),&mut xyz,&mut ids).unwrap());
        if cast {valid(kg::p3_query_finite(&xyz).unwrap(),"query shape bounds")?;}
        let vertices=xyz.chunks_exact(3).map(|p|Point([p[0],p[1],p[2]])).collect();
        if meta.rounded {return Ok(Convex::rounded(vertices,meta.radius));}
        let polygons=ids[..start].windows(2).map(|p|ids[start+p[0] as usize..start+p[1] as usize]
            .iter().map(|&v|v as usize).collect());
        let edges=ids[end..].chunks_exact(2).map(|e|[e[0] as usize,e[1] as usize]).collect();
        Ok(Convex::spatial(vertices,polygons,edges,true))
    }
}
