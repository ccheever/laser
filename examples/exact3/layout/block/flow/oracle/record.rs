use lb_native::record_packet;
impl Turn {
    fn finish(&mut self, t:&Turn, c:&Child, f:&MeasuredBlockFrame, answer:&FrameStep) {
        self.child(c);
        self.frame(f);
        if self.set_offer {let Available::Definite(x)=c.space.available[0] else{panic!()};self.offer=x.raw();}
        if self.set_inline {self.fixed_inline=c.space.fixed[0].unwrap().0.raw();}
        if self.set_block {self.fixed_block=c.space.fixed[1].unwrap().0.raw();}
        if self.share {
            self.space_pos=c.space.margin_strut.positive.raw();
            self.space_neg=c.space.margin_strut.negative.raw();
            self.has_child_floor=c.space.clearance_floor.is_some();
            self.child_floor=raw(c.space.clearance_floor);
        }
        if self.set_origin {
            let p=c.space.bfc_offset.unwrap();
            self.bx=p.x.raw();self.by=p.y.raw();
        }
        if f.rects().len() as u64>t.count {
            let e=f.rects().last().unwrap();
            self.publish=true;
            self.ex_side=e.side as u32;
            self.ex_x=e.rect.x.raw();self.ex_y=e.rect.y.raw();
            self.ex_w=e.rect.width.raw();self.ex_h=e.rect.height.raw();
        }
        self.action=match answer {
            FrameStep::Continue if matches!(f.phase,Phase::Children)=>3,
            FrameStep::Continue=>0,
            FrameStep::Ask(q) if matches!(q.kind,QuestionKind::Intrinsic(_))=>1,
            FrameStep::Ask(_)=>2,
            FrameStep::Refuse(_)=>4,
            _=>unreachable!(),
        };
    }
    fn query(&mut self,y:U,bottom:U) {
        self.band_request=true;
        self.qy=y.raw();
        self.qb=bottom.raw();
    }
}
