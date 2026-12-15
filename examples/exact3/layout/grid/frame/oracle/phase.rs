fn phase_words(f:&GridFrame,budget:&Budget,held:usize)->[i64;12]{
    let phase=match f.phase{Phase::Initialize=>0,Phase::PrepareRepeat(_)=>1,Phase::Place=>2,Phase::Size(_)=>3,Phase::ReviewInline=>4,Phase::Layout=>5,Phase::Position=>6,Phase::Forward(_,_)=>7,Phase::OutOfFlow=>8,Phase::Publish=>9,Phase::Release=>10};
    let pending=match &f.pending{None=>0,Some(Pending::Contribution(..))=>1,Some(Pending::FitInline(..))=>2,Some(Pending::Layout(..))=>3,Some(Pending::PositionedIntrinsic(_))=>4,Some(Pending::PositionedLayout(_))=>5};
    let (count,oof)=f.placement.as_ref().map_or((0,0),|p|(p.items.len(),p.out_of_flow.len()));
    [phase,pending,budget.remaining as i64,f.index as i64,f.inline_contributions.len() as i64,f.repeat_columns as i64,matches!(f.kind,QuestionKind::Intrinsic(_)) as i64,count as i64,f.laid_out.len() as i64,oof as i64,f.positioned.len() as i64,held as i64]
}
