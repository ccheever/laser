use crate::{bake::BakedSession, BakeError};
use exact_plan::NodesId;

pub(crate) fn lint_at(runner:&mut BakedSession,viewport:(f32,f32),answered:bool)->Result<(),BakeError>{
    let mut error=None;
    for root in runner.roots(){
        if let Err(message)=runner.compute_layout(root,viewport.0,viewport.1) {
            let mut b=vec![0;16];
            b[0..4].copy_from_slice(&runner.site_of(root).map_or(!0,|x|x.0).to_le_bytes());
            b[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
            b.extend(message.as_bytes());
            error=Some(b);
            break;
        }
    }
    let input=error.unwrap_or_else(||crate::lint_loan::pack(runner,viewport,answered));
    let mut dst=vec![0;256];
    loop {
        let n=cli_k::cli_lint_at(&input,&mut dst).expect("K lint trap");
        if n==0 {return Ok(())}
        if n== -1 {dst.resize(dst.len().checked_mul(2).unwrap(),0);continue}
        let site=u32::from_le_bytes(dst[..4].try_into().unwrap());
        let bytes=&dst[4..usize::try_from(n).expect("invalid lint loan")];
        let (id,message)=std::str::from_utf8(bytes).unwrap().split_once('\0').unwrap();
        let id=match id {
            "bake-zero-size"=>"bake-zero-size",
            "bake-scroll-unbounded"=>"bake-scroll-unbounded",
            "bake-layout"=>"bake-layout",
            _=>panic!("invalid K lint tag"),
        };
        return Err(BakeError::Lint{site:(site!=u32::MAX).then_some(NodesId(site)),id,message:message.to_owned()});
    }
}
