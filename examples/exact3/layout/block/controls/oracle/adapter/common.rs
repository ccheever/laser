fn ct_tag(k:&QuestionKind)->u32{match k{QuestionKind::Layout(_)=>0,QuestionKind::Measure(_)=>1,QuestionKind::Intrinsic(_)=>2}}
fn ct_space(k:&QuestionKind)->Option<&ConstraintSpace>{match k{QuestionKind::Layout(s)|QuestionKind::Measure(s)=>Some(s),_=>None}}
fn ct_unit(v:u32)->LayoutUnit{LayoutUnit::from_raw(v as i32)}
fn ct_raw(v:LayoutUnit)->u32{v.raw() as u32}
fn ct_optional(v:Option<LayoutUnit>)->u32{v.map_or(0,ct_raw)}
fn ct_leaf(v:LeafSizing)->u32{match v{LeafSizing::Intrinsic=>0,LeafSizing::Block{..}=>1,LeafSizing::BlockText=>2,LeafSizing::Replaced{..}=>3,LeafSizing::Button=>4}}
fn ct_len(x:LengthValue)->u32{match x{LengthValue::Auto=>0,LengthValue::Px(_)=>1,_ if x.is_percentage()=>2,_=>3}}
