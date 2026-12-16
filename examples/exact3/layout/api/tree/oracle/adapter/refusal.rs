fn refusal_parts(v:Option<&LayoutRefusal>)->(u32,u64,&'static str) {
    use LayoutRefusal::*;
    match v {
        None=>(9,0,""),
        Some(UnsupportedWritingMode)=>(9,1,""),
        Some(UnlinkedSolver(s))=>(9,2,s),
        Some(UnsupportedSpace)=>(9,4,""),
        Some(UnsupportedFragmentation(s))=>(9,5,s),
        Some(Busy)=>(9,6,""),
        Some(UnknownNode)=>(9,7,""),
        Some(MisplacedFlexItemKeywords)=>(9,8,""),
        Some(GridTrackLimit{maximum})=>(17,*maximum as u64,""),
        Some(InvalidLength(d))=>(9,9+*d as u64,""),
        Some(Leaf(reason))=>(9,14+*reason as u64,""),
    }
}
