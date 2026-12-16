"""Lend the scene provider's typed lists to the job in the disposable mirror."""
from scheduler import span
from workspace import method


def install(src, job):
    path=src/"receipt.rs"
    s=path.read_text()
    s=s.replace("pub struct ReceiptDiffJob {","pub struct ReceiptDiffJob {\n    loan: [u64;9], image: [u64;25],")
    s=span(s,"        if let Some(id) = base {\n            arena.retain(id)", "        let visit = |id|", """
        Self::new_for_job(arena,base,root,0,0)
    }
    pub(crate) fn new_for_job(arena:&FragmentArena,base:Option<FragmentId>,root:FragmentId,session:u64,serial:u64)->Self {
        let mut loan=[session,serial,0,base.map_or(u32::MAX,|v|v.0) as u64,root.0 as u64,0,0,0,0];
        let mut image=[0;25];
        let first=jobs_k::ffi::la_jobs_diff(&mut loan,&mut image,0,0).unwrap();
        assert_ne!(first,0,"missing receipt hold");
        Self::effects(arena,&mut loan,&mut image,first);
""")
    s=s.replace("            initial: Some(Pair {","            loan,image,initial: Some(Pair {",1)
    s=method(s,"step",body="""
        let ticket=self.command(2,0);
        self.finished=self.image[3]!=0;
        let reply=self.step_patched(budget,&mut None);
        self.project();
        self.command(3,ticket);
        reply
    """)
    s=method(s,"keep",body="""
        let retire=self.command(4,receipt.ops.len() as u64)-1;
        assert_eq!(retire,self.ops.chunks.len() as u64);
        self.arena.retire_values(core::mem::take(&mut self.ops.chunks));
        self.ops.tail=receipt.ops;
        self.finished=self.image[3]!=0;
    """)
    s=method(s,"kept",body="""
        let count=self.command(5,0)-1;
        assert_eq!(count,self.ops.tail.len() as u64);
        self.finished=self.image[3]!=0;
        LayoutReceipt {
            base_root:(self.image[0]!=u32::MAX as u64).then_some(FragmentId(self.image[0] as u32)),
            new_root:FragmentId(self.image[1] as u32),
            ops:core::mem::take(&mut self.ops.tail),
        }
    """)
    s=span(s,"impl Drop for ReceiptDiffJob {","        if !self.finished {","""impl ReceiptDiffJob {
    fn command(&mut self,cmd:u32,arg:u64)->u64 {
        let result=jobs_k::ffi::la_jobs_diff(&mut self.loan,&mut self.image,cmd,arg).unwrap();
        assert_ne!(result,0,"invalid receipt transition");
        result
    }
    fn project(&mut self) {
        self.image[2]=self.initial.is_some() as u64;
        self.image[3]=self.finished as u64;
        self.image[4]=self.lists.len() as u64;
        self.image[6]=self.by_id.len() as u64;
        self.image[8]=self.ops.tail.len() as u64;
        self.image[9]=self.ops.chunks.len() as u64;
        self.image[10]=self.ops.next as u64;
    }
    fn effects(arena:&FragmentArena,h:&mut [u64],s:&mut [u64],mut op:u64) {
        while op!=0 {
            let id=FragmentId(op as u32);
            match op>>32 {1|2=>arena.retain(id),4|5=>arena.release(id),_=>unreachable!()}
            op=jobs_k::ffi::la_jobs_diff(h,s,1,op).unwrap();
        }
    }
}
impl Drop for ReceiptDiffJob {
    fn drop(&mut self) {
        self.project();
        let retire=self.command(6,0)-1;
""")
    s=s.replace("        if !self.finished {\n            self.arena.retire_values", """        if self.image[3]==0 {
            assert_eq!(retire,self.ops.chunks.len() as u64);
            assert_eq!(self.image[17],self.lists.len() as u64);
            self.arena.retire_values""")
    s=s.replace("""        if let Some(id) = self.base {
            self.arena.release(id)
        }
        self.arena.release(self.root)""","""        let op=jobs_k::ffi::la_jobs_diff_effect(&self.loan).unwrap();
        Self::effects(&self.arena,&mut self.loan,&mut self.image,op);""")
    path.write_text(s)
    return job.replace("ReceiptDiffJob::new(","ReceiptDiffJob::new_for_job(").replace(
        "self.state.accepted,\n                        root,", "self.state.accepted,\n                        root,self.state.session,self.state.serial,")
