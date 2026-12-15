fn raw(u: Option<U>)->i32 { u.unwrap_or_default().raw() }
impl Turn {
    fn frame(&mut self,f:&MeasuredBlockFrame){
        self.pending_p=f.pending.positive.raw();
        self.pending_n=f.pending.negative.raw();
        self.leading_p=f.leading.positive.raw();
        self.leading_n=f.leading.negative.raw();
        self.resolved=f.resolved_leading.raw();
        self.extent=f.width.raw();
        self.cursor=f.cursor.raw();
        self.parent_adjoins=f.adjoins;
        self.cleared=f.cleared_end_margin;
        self.content=f.has_content;
        self.measured=f.measured;
        if let Some(ex)=f.extras.as_deref(){
            self.indexed=ex.indexed_edges as u64;
            self.has_top=ex.float_top.is_some();
            self.float_top=raw(ex.float_top);
            self.float_bottom=ex.float_bottom.raw();
            self.has_left=ex.clear_bottom[0].is_some();
            self.has_right=ex.clear_bottom[1].is_some();
            self.bottom_left=raw(ex.clear_bottom[0]);
            self.bottom_right=raw(ex.clear_bottom[1]);
        }
    }
    fn inputs(f:&MeasuredBlockFrame,s:&BoxStyle,parent:&BoxStyle,space:&ConstraintSpace,m:LayoutSides,j:Option<(Justify,bool)>)->Self {
        let mut t=Self::default();
        t.frame(f);
        t.mode=parent.writing.mode as u32;
        t.dir=parent.writing.direction as u32;
        t.child_mode=s.writing.mode as u32;
        t.side=s.float as u32;
        t.clear=s.clear as u32;
        t.own=grid_tag(s.grid_item.justify_self);
        t.items=grid_tag(parent.grid_container.justify_items);
        t.position=s.position as u32;
        t.have_rules=f.justify.is_some();
        t.rtl_rule=f.applies(BlockRule::RightToLeftPlacement);
        t.aligned_rule=f.applies(BlockRule::AlignedBlockMargins);
        t.auto_width=s.size[0]==LengthValue::Auto;
        t.auto_height=s.size[1]==LengthValue::Auto;
        [t.auto_top,t.auto_right,t.auto_bottom,t.auto_left]=s.margin.map(|x|x==LengthValue::Auto);
        [t.intrinsic,t.min_kw,t.max_kw]=[s.size[0],s.min_size[0],s.max_size[0]].map(LengthValue::is_intrinsic_keyword);
        t.definite=matches!(space.available[0],Available::Definite(_));
        t.independent=f.independent;
        [t.mt,t.mr,t.mb,t.ml]=[m.top,m.right,m.bottom,m.left].map(U::raw);
        t.start=f.metrics.start.x.raw();
        t.inner=raw(f.metrics.inner(0));
        t.size=raw(f.metrics.size[0]);
        t.edges=f.metrics.edges[0].raw();
        t.has_inner=f.metrics.inner(0).is_some();
        t.has_size=f.metrics.size[0].is_some();
        t.ox=f.origin().x.raw();
        t.oy=f.origin().y.raw();
        t.floor=raw(f.space.clearance_floor);
        t.has_floor=f.space.clearance_floor.is_some();
        t.has_origin=f.space.bfc_offset.is_some();
        t.count=f.rects().len() as u64;
        t.justify=justify_tag(j);
        t.has_ex=space.exclusions.is_some();
        t.ex_id=space.exclusions.map_or(0,|id|id.0);
        t
    }
    fn child(&mut self,c:&Child){
        self.stage=c.stage as u32;
        self.bfc=c.bfc;
        self.floating=c.float;
        self.adjoins=c.adjoins;
        self.clears=c.clears;
        self.has_clear=c.clearance.is_some();
        self.has_next=c.next.is_some();
        self.has_preferred=c.preferred.is_some();
        self.assumed=c.assumed.is_some();
        if let Some((y,id,collapse))=c.assumed{
            self.assumed_y=y.raw();
            self.assumed_has_id=id.is_some();
            self.assumed_id=id.map_or(0,|v|v.0);
            self.assumed_collapse=collapse;
        }
        self.positive=c.strut.positive.raw();
        self.negative=c.strut.negative.raw();
        self.base=c.base.raw();
        self.y=c.y.raw();
        self.x=c.x.raw();
        self.clearance=raw(c.clearance);
        self.left=c.l.raw();
        self.right=c.r.raw();
        self.next_y=raw(c.next);
        self.required=c.required.raw();
        self.preferred=raw(c.preferred);
        [self.min_inline,self.max_inline]=c.inline_limits.map(U::raw);
        self.probe=c.probe_height.raw();
        self.export_x=c.export_origin.x.raw();
        self.export_y=c.export_origin.y.raw();
        self.scan=c.scan as u64;
        self.attempts=c.attempts as u64;
    }
    fn start(c:&Child,f:&MeasuredBlockFrame,s:&BoxStyle,p:&BoxStyle)->Self {
        let mut t=Self::inputs(f,s,p,&c.space,c.m,c.justify);
        t.op=1;
        t.child(c);
        t.export_count=c.exports.len() as u64;
        if let Some(e)=c.exports.get(c.scan){
            t.rx=e.rect.x.raw();
            t.ry=e.rect.y.raw();
            t.rw=e.rect.width.raw();
            t.rh=e.rect.height.raw();
            t.rside=e.side as u32;
        }
        t
    }
    fn fragment(&mut self,size:LayoutSize,y:Option<U>,out:Option<ExclusionSpaceId>,collapse:bool,proof:HeightProof,end:MarginStrut){
        self.fw=size.width.raw();
        self.fh=size.height.raw();
        self.frag_y=raw(y);
        self.has_frag_y=y.is_some();
        self.has_out=out.is_some();
        self.out_id=out.map_or(0,|id|id.0);
        self.collapses=collapse;
        self.unproved=proof==HeightProof::Unproved;
        self.fp=end.positive.raw();
        self.fnn=end.negative.raw();
    }
    fn metrics(&mut self,m:&Metrics){
        self.has_w=m.size[0].is_some();
        self.has_h=m.size[1].is_some();
        self.w=raw(m.size[0]);
        self.h=raw(m.size[1]);
        self.minimum=m.min[0].raw();
        self.low=m.clamp(0,U::MIN).raw();
        self.high=m.clamp(0,U::MAX).raw();
    }
    fn edges(&mut self,l:Option<U>,r:Option<U>){
        self.has_bl=l.is_some();self.bl=raw(l);
        self.has_br=r.is_some();self.br=raw(r);
    }
    fn end(&mut self,y:Option<U>)->Option<U>{
        self.has_end=y.is_some();self.end_y=raw(y);y
    }
    fn empty(&mut self,ctx:&StepContext<'_>,node:NodeKey)->bool{
        self.children_empty=ctx.tree.children(node).is_empty();
        self.text_empty=self.children_empty && ctx.tree.text(node).is_empty();
        self.leaf=self.text_empty && ctx.tree.has_measured_leaf(node);
        self.text_empty && !self.leaf
    }
}
