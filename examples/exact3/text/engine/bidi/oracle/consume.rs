
#[cfg(test)]
#[test]
fn te_consume(){
    use crate::{items::ItemKind,work::finish,bidi};
    use exact_layout::*;
    let mut w=Work::default();
    w.can_wait_for_shaping=true;
    let p=finish(bidi::resolve_steps("aא",None,None,false,false,&mut w));
    assert_eq!(p.line(0..2).levels,[Some(0),Some(1)]);
    let mut empty=Work::default();
    empty.can_wait_for_shaping=true;
    finish(bidi::resolve_steps("",None,None,false,false,&mut empty));
    assert_eq!(empty.steps,0);
    let mut flow=Flow::default();
    flow.push_raw('a',0..1,0,ItemKind::Text);
    flow.push_raw('b',1..2,0,ItemKind::Text);
    flow.finish_indices();
    let styles=[TextStyle::default()];
    let mut work=Work::default();
    let input=finish(project_break_input(&flow,&styles,false,&mut work));
    assert_eq!(input.visible.text,"ab");
    assert_eq!(input.original,[0,1,2]);
    assert_eq!(work.steps,0);
    struct Words;
    impl Shaper for Words {
        fn shape(&mut self,_:&ShapeRequest<'_>)->ShapedRun{unreachable!()}
        fn metrics(&mut self,_:FontId)->FontMetrics{unreachable!()}
        fn fallback(&mut self,_:&str,_:&FontStyle,_:Lang)->Vec<(std::ops::Range<usize>,FontId)>{unreachable!()}
        fn capabilities(&self)->ShaperCapabilities{unreachable!()}
        fn word_boundaries(&mut self,_:&str,_:Lang)->Option<Segmentation>{
            Some(Segmentation{boundaries:vec![3],provider:"test".into(),version:"1".into()})
        }
    }
    let mut flow=Flow::default();
    flow.push_raw('ก',0..3,0,ItemKind::Text);
    flow.push_raw('ข',3..6,0,ItemKind::Text);
    flow.finish_indices();
    let (_,segments)=finish(for_flow(&flow,&styles,&mut Words,&[0,3,6],Default::default(),[false;5],&mut work));
    assert_eq!(segments[0].boundaries,[3]);
}
