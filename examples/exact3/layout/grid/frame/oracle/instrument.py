from pathlib import Path

def instrument(src):
    path=src/'oof.rs'
    x=path.read_text()
    def before(old,code):
        nonlocal x
        assert x.count(old)==1,old
        x=x.replace(old,code+'\n'+old)
    before('        if !contains {\n            if let Some(entry)', '''        let has_cb=inherited.is_some_and(|e|e.containing_block.is_some());
        emit(1,&[inherited.is_some() as i64,has_cb as i64,(ctx.tree.style(ctx.node).position!=Position::Static) as i64,
            (style.position==Position::Fixed) as i64,root as i64,ctx.tree.parent(ctx.node).is_none() as i64,(style.position==Position::Absolute) as i64],
            &[establishes as i64,contains as i64,(establishes && style.position==Position::Absolute && !has_cb) as i64]);''')
    before('        let writing = self.geometry.as_ref().unwrap().writing;', '        let flow_in=projection(self,index,f_size,f_baselines,style);')
    before('        let mut offset = flow;', '''        let mut expected=vec![raw(flow.x),raw(flow.y)];
        expected.extend_from_slice(&bl(self.baselines.first)[1..]);
        expected.extend_from_slice(&bl(self.baselines.last)[1..]);
        let order=logical_edges(writing,[0,1,2,3]);
        let mut margins=[0;4];
        for axis in 0..2 { for side in 0..2 { margins[order[axis][side]]=raw(geometry.margin[axis][side].unwrap_or_default()); } }
        expected.extend(margins);
        emit(2,&flow_in,&expected);''')
    before('        let container = self.logical_size();','''        let mut expected=[raw(size.width),raw(size.height),proof as i64,0,0,0,0,0];
        if let [Some(x),Some(y)]=spans{
            let span=[unit(x[1]-x[0]),unit(y[1]-y[0])];
            let off=physical_offset(geometry.writing,self.logical_size(),span,[raw(geometry.start[0])+x[0],raw(geometry.start[1])+y[0]]);
            let size=physical_size(geometry.writing,span);
            expected[3..].copy_from_slice(&[1,raw(off.x),raw(off.y),raw(size.width),raw(size.height)]);
        }
        emit(3,&publication(self),&expected);''')
    base=Path('frame/oracle')
    path.write_text(x+'\n'+(base/'inputs.rs').read_text()+'\n'+(base/'harvest.rs').read_text())
    # Preserve the Rust branch actually taken, including child resumptions.
    path=src/'lib.rs'
    x=path.read_text()
    start=x.index('    fn advance(&mut self,')
    prefix=x[:start]
    x=x[start:]
    x=x.replace('while budget.charge(1) {','''loop {
            let mut before=phase_words(self,budget,self.refs.retained.len()).to_vec();
            before.push(budget.spent as i64);
            let charged=budget.charge(1);
            let trace=|op:i64| {
                thread_local! {static SEEN:std::cell::RefCell<std::collections::BTreeSet<(i64,i64,i64,bool)>>=Default::default();}
                if SEEN.with(|x| x.borrow_mut().insert((before[0],before[1],op,before[2]<=1))) {
                    oof::emit(4,&before,&[op,before[2]-charged as i64,(before[12]+charged as i64).min(u32::MAX as i64)]);
                }
            };
            if !charged {trace(1); break;}''',1)
    for op,pattern in enumerate(['Contribution(axis, index, saved_spec)','FitInline(index, mut geometry, measure, offer)','Layout(index, geometry)','PositionedIntrinsic(mut position)','PositionedLayout(position)'],21):
        old='Pending::'+pattern+' => {'
        assert x.count(old)==1,old
        x=x.replace(old,old+f' trace({op});')
    for op,pattern in [(2,'Initialize'),(3,'PrepareRepeat(axis)'),(5,'Size(axis)'),(15,'Forward(index, in_flow)'),(17,'Publish')]:
        old='Phase::'+pattern+' => {'
        assert x.count(old)==1
        x=x.replace(old,old+f' trace({op});')
    for old,new in [
        ('Phase::Place => match self.placement.as_mut().unwrap().step(ctx)', 'Phase::Place => match {trace(4);self.placement.as_mut().unwrap().step(ctx)}'),
        ('Phase::OutOfFlow => match self.position_next(ctx)', 'Phase::OutOfFlow => match {trace(16);self.position_next(ctx)}'),
        ('if self.index < self.inline_contributions.len() {','if self.index < self.inline_contributions.len() { trace(6);'),
        ('let result = if self.repeat_columns {','let result = if self.repeat_columns { trace(7);'),
        ('} else if matches!(self.kind, QuestionKind::Intrinsic(_)) {','} else if matches!(self.kind, QuestionKind::Intrinsic(_)) { trace(8);'),
        ('                            self.start_layout();','                            trace(9); self.start_layout();'),
        ('if let Some(&item) = self.placement.as_ref().unwrap().items.get(self.index) {','if let Some(&item) = self.placement.as_ref().unwrap().items.get(self.index) { trace(10);'),
        ('                    self.phase = Phase::Position;','                    trace(11);self.phase = Phase::Position;'),
        ('if self.index < self.laid_out.len() {','if self.index < self.laid_out.len() { trace(12);'),
        ('self.phase = if has_oof {','trace(if has_oof {13}else{14}); self.phase = if has_oof {'),
        ('Phase::Release => {','Phase::Release => { trace(if self.refs.retained.is_empty(){19}else{18});')]:
        assert x.count(old)==1,old
        x=x.replace(old,new)
    old='        let contribution = Contribution {'
    site=prefix.index(old,prefix.index('    fn record_contribution('))
    before=prefix.index('        if axis == 1 && orthogonal {',prefix.index('    fn record_contribution('))
    prefix=prefix[:before]+'''        let original=(min_content,max_content);
'''+prefix[before:site]+'''        let align=item_alignment(ctx.tree.style(ctx.node),style,axis).0;
        let tag=match align{AlignSelf::Baseline=>1,AlignSelf::LastBaseline=>2,_=>0};
        let raw=|v:LayoutUnit|v.raw() as i64;
        let opt=|v:Option<LayoutUnit>|v.map_or(2147483648,raw);
        let args=[axis as i64,orthogonal as i64,opt(parent.basis[1]),raw(margin[0]),raw(margin[1]),raw(original.0),raw(original.1),
            raw(min_bound),opt(max_size.map(outer_size)),opt(preferred.map(outer_size)),has_kw_bounds as i64,content_minimum as i64,
            (style.min_size[child_axis]==LengthValue::Auto) as i64,intrinsic_inline_min as i64,min_size.is_some() as i64,
            raw(authored_min.map_or(edges,outer_size)),span.len() as i64,horizontal as i64,measured_baseline.is_some() as i64,tag,
            logical_edges(parent.writing,style.margin)[axis].contains(&LengthValue::Auto) as i64,
            cyclic_baseline(style,measured_baseline.unwrap_or_default(),tag==2,calc) as i64,
            parent.writing.reversed_physical_axes()[1] as i64,0,self.reviewed_columns as i64,row_dependent_ratio(style) as i64];
''' +prefix[site:]
    old='        if axis == 0 && !self.reviewed_columns {'
    assert prefix.count(old)==1
    prefix=prefix.replace(old,'''        let c=contribution;
        oof::emit(5,&args,&[c.specified_size as i64,c.cap_automatic_minimum as i64,raw(c.minimum),raw(c.authored_minimum),
            raw(c.explicit_minimum),raw(c.min_content),raw(c.max_content),raw(min_content),raw(max_content),
            (axis==0 && !self.reviewed_columns) as i64,(row_dependent_ratio(style)||orthogonal) as i64,
            baseline.is_some() as i64,baseline.is_some_and(|p|p.0) as i64,(baseline.is_some() && tag==2) as i64]);
'''+old)
    path.write_text(prefix+x+'\n'+(base/'phase.rs').read_text())
    for module in ['lib.rs','oof.rs']:
        path=src/module
        original=path.read_text()
        for mark,event,arg,n,flow in [
            ('Phase::PrepareRepeat(0);',1,'0','0','false'),
            ('Phase::PrepareRepeat(1);',1,'1','0','false'),
            ('Phase::Place;',2,'0','0','false'),
            ('Phase::Size(axis);',3,'axis as i64','0','false'),
            ('Phase::ReviewInline;',4,'0','0','false'),
            ('Phase::Layout;',5,'0','0','false'),
            ('Phase::Position;',6,'0','0','false'),
            ('Phase::Forward(0, in_flow);',7,'0','0','in_flow'),
            ('Phase::Publish;',9,'0','0','false'),
            ('Phase::Release;',10,'0','0','false'),
        ]:
            site='self.phase = '+mark
            original=original.replace(site,site+f' transition_sample(self,{event},{arg},{n},{flow});')
        for mark,event,arg,n,flow in [('if has_oof {',8,'has_oof as i64','0','false'),('if index + 1 < oof_len {',13,'index as i64','oof_len','in_flow')]:
            if module=='lib.rs':
                start=original.index('self.phase = '+mark)
                end=original.index('};',start)+2
                original=original[:end]+f' transition_sample(self,{event},{arg},{n},{flow});'+original[end:]
        path.write_text(original)
