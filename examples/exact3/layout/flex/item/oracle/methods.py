# Method, input projection and observed output. Adapter generation uses the
# same input projections but never evaluates these expected expressions.
VALUES=[
 ("supply_content","Some(s),None,&[min.raw() as u32,max.raw() as u32,replaced as u32]","item_words(self)"),
 ("target","Some(s),None,&[]","[answer.base.raw() as u32,answer.min.raw() as u32,answer.max.raw() as u32,answer.grow.to_bits(),answer.shrink.to_bits()]"),
 ("margin_sum","None,Some(c),&[a as u32]","[answer as u32,(answer>>32) as u32]"),
 ("stretched","None,Some(c),&[line.raw() as u32]","[answer.raw() as u32]"),
 ("cross_offer","None,Some(c),&[]","[answer.is_some() as u32,raw(answer)]"),
 ("fitted_inline","None,None,&size_args(available,sizes)","[answer.raw() as u32]"),
 ("resolve_inline_keywords","Some(s),None,&size_args(offer,sizes)","item_words(self)"),
 ("read_content",None,"item_words(self)"),
 ("transfers_flexed_height","Some(style),None,&[]","[answer as u32]"),
 ("uses_ratio_content_floor","Some(s),None,&[]","[answer as u32]"),
 ("baseline_at_end","None,Some(c),&[]","[answer as u32]"),
 ("cross_baseline","None,Some(c),&baseline_args(writing,lines)","[answer.raw() as u32]"),
]

def projection(args):
    return f"request(self,{args})" if args else "answer_words(self,ctx,offer,c)"

QUESTIONS=[
 ("intrinsic_input","input_request(tree,node,space)","kind_words(&QuestionKind::Intrinsic(answer))"),
 ("base_space","request(self,Some(s),Some(c),&[])","space_words(&answer)"),
 ("fit_inline_question","with_tree(request(self,Some(s),Some(c),&[probe_ratio_minimum as u32]),ctx.tree,self.node)","fit_words(answer.as_ref())"),
 ("content_question","with_tree(request(self,Some(s),Some(c),&[fitted_inline.is_some() as u32,raw(fitted_inline)]),ctx.tree,self.node)","question_words(&answer)"),
 ("layout_question","request(self,Some(s),Some(c),&layout_args(main,stretch,measure,ratio_content_floor))","question_words(&answer)"),
 ("wrapped_cross_fit","wrap_request(self,style,c,tree,parent,kind)","wrapped_words(kind,answer)"),
]
