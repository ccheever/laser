from pathlib import Path
import shutil, os
tree=Path(os.environ['RUST_TREE'])
work=Path(os.environ['TMPDIR'])
stage=work/'mirror'
crate=stage/'engine/origin'
src=crate/'src'
def base():
    if not stage.exists():
        shutil.copytree(tree,stage,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    plan=Path('plan/src/collection.rs')
    if (stage/plan).read_bytes()!=(tree/plan).read_bytes():
        shutil.copyfile(tree/plan,stage/plan)
    for name in 'lib links hook served paged styled development catalog'.split():
        shutil.copyfile(tree/f'engine/origin/src/{name}.rs',src/f'{name}.rs')
    for f in ['build.rs','src/probe.rs','src/wire.rs','tests/eo_endpoints.rs']:
        (crate/f).unlink(missing_ok=True)
def replace(name,before,after):
    path=src/(name+'.rs')
    text=path.read_text()
    assert text.count(before)==1, before
    path.write_text(text.replace(before,after))
def observe():
    base()
    for f in ['probe.rs','wire.rs']:
        shutil.copyfile('oracle/'+f,src/f)
    replace('lib','mod catalog;', 'mod probe; mod wire; mod catalog;')
    replace('lib','let declaration = opened.declaration().clone();','probe::observe(opened,&origin.app_id);\n        let declaration = opened.declaration().clone();')
    replace('links','    pub(super) fn check(self, plan: &CollectionPlan) -> Result<(), String> {','''    pub(super) fn check(self, plan: &CollectionPlan) -> Result<(), String> {
        let code = |x: Self| {
            [x.decode_mapped.is_some(), x.window.is_some(), x.ranked.is_some(),
             x.projected.is_some(), x.paging.is_some(), x.projected.is_some_and(|p|p.capture.is_some()),
             x.paging.is_some_and(|p|p.mapped)].iter().enumerate().map(|(i,b)| u32::from(*b)<<i).sum::<u32>()
        };
        let result=self.original_check(plan);
        probe::emit(format!("links {} {} {} {}",wire::facts(plan),code(self),code(Self::for_admitted_plan(plan)),result.is_ok()));
        result
    }
    fn original_check(self, plan: &CollectionPlan) -> Result<(), String> {''')
    replace('lib','    places\n}', '''    let mut events = Vec::new();
    for (i,site) in sites.iter().enumerate() {
        events.extend(site.argument.offset.to_le_bytes());
        events.push((site.operation == set) as u8);
        events.push(places.contains_key(&i) as u8);
    }
    if !events.is_empty() {
        probe::emit(format!("sets {} {} {}",probe::hex(&events),read_at.len(),places.len()));
    }
    places
}''')
    replace('lib','                let due =\n                    hook.state','''                probe::emit(format!("turn {} {} {} {} {} {}",
                    matches!(turn.cause,Cause::Deliver(_)), turn.verdict==Verdict::Accepted,
                    turn.verdict==Verdict::ReplyRefused,!turn.writes.is_empty(),accepted,wrote));
                let due =
                    hook.state''')
    replace('paged','    let (number, max) = (page.page, u32::from(page.paging.max_pages));','''    let (number, max) = (page.page, u32::from(page.paging.max_pages));
    let duplicate = next.as_ref().is_some_and(|n|page.seen.contains(&n.token));
    let observe = |result| probe::emit(format!("next {number} {max} {} {duplicate} {result}",next.is_some()));''')
    replace('paged','            return Err(failure(served, "PageCapExceeded", &what));','            observe(1);\n            return Err(failure(served, "PageCapExceeded", &what));')
    replace('paged','            return Err(failure(served, "RepeatedNextCursor", &what));','            observe(2);\n            return Err(failure(served, "RepeatedNextCursor", &what));')
    replace('paged','    let value = |row: &Row| crate::row_value(shape, row);', '')
    replace('paged','    let rows = match served.convert_ranked {','''    #[cfg(test)]
    let unseeded = page.seed == PageSeed::None;
    #[cfg(not(test))]
    let unseeded = true;
    if unseeded {observe(0);}
    let rows = match served.convert_ranked {''')
    replace('hook','        if let Some((_, val)) = self.overrides.iter().find(|(id, _)| *id == slot) {','''        let ids=self.overrides.iter().flat_map(|(id,_)|id.0.to_le_bytes()).collect::<Vec<_>>();
        let found=self.overrides.iter().position(|(id,_)|*id==slot).unwrap_or(self.overrides.len());
        crate::probe::emit(format!("override {} {} {found}",slot.0,crate::probe::hex(&ids)));
        if let Some((_, val)) = self.overrides.iter().find(|(id, _)| *id == slot) {''')
    replace('hook','            if !args.contains_key(&key) {','''            let ids=args.keys().flat_map(|&(a,b):&(u32,u32)|[a,b]).flat_map(u32::to_le_bytes).collect::<Vec<_>>();
            let found=args.keys().position(|k|*k==key).unwrap_or(args.len());
            crate::probe::emit(format!("arg {} {} {found} {}",key.0,key.1,crate::probe::hex(&ids)));
            if !args.contains_key(&key) {''')
    replace('lib','        if kind != capability.kind || reply.kind() != kind || answered_op != op {','''        let sig=format!("{} {} {} {} {} {}",kind as u32+1,capability.kind as u32+1,reply.kind() as u32+1,
            op.is_some(),answered_op.is_some(),answered_op==op);
        if kind != capability.kind || reply.kind() != kind || answered_op != op {
            probe::emit(format!("admit {sig} 4"));''')
    replace('lib','        if kind == CollectionKind::Read && self.state().is_some_and(|s| s.superseded(read)) {','''        probe::emit(format!("admit {sig} 0"));
        if kind == CollectionKind::Read && self.state().is_some_and(|s| s.superseded(read)) {''')
    replace('styled','            for site in &opened.declaration().sites {\n                links.check_code(&plan, site.argument)?;','''            let sites=&opened.declaration().sites;
            for (i,site) in sites.iter().enumerate() {
                let answer=links.check_code(&plan, site.argument);
                probe::emit(format!("style {} {i} {}",sites.len(),answer.is_ok()));
                answer?;''')
    replace('development','        while self.engine.posted_len() > 0 {','''        let depth=self.engine.posted_len();
        let mut drained=0;
        while self.engine.posted_len() > 0 {
            drained+=1;''')
    replace('development','        let typed = self.engine.type_from_host(test_id, text);','''        let typed = self.engine.type_from_host(test_id, text);
        probe::emit(format!("typing {depth} {drained}"));''')
    replace('paged','    page.answered\n        .set(result.as_ref().ok().map(|ack| ack.load_id));','''    page.answered
        .set(result.as_ref().ok().map(|ack| ack.load_id));
    if let (Ok(ack),Some((number,_)))=(&result,&page.committing){
        #[cfg(test)]
        let clean=page.seed==PageSeed::None;
        #[cfg(not(test))]
        let clean=true;
        if clean {
            let tag=format!("{} {} {} {} {} {} {} {}",page.closed,number,page.load_id.is_some(),page.load_id.unwrap_or_default(),page.next.is_some(),ack.load_id,ack.page,ack.final_page);
            let answer=original_answer_projection(slot,result,shape);
            let projection=match &answer {
                Ok(OriginAnswer::Paged{..}) if ack_load(&page.answered)==1=>1,
                Ok(OriginAnswer::Paged{..})=>5,
                Ok(OriginAnswer::Served(Ok(_)))=>4,
                Ok(OriginAnswer::Served(Err(_)))=>2,
                Err(_)=>3,
                _=>unreachable!(),
            };
            probe::emit(format!("ack {tag} {projection}"));
            return answer;
        }
    }
    original_answer_projection(slot,result,shape)
}
fn ack_load(cell:&std::cell::Cell<Option<u64>>)->u64{cell.get().unwrap()}
fn original_answer_projection(slot:&PageSlot,result:Result<PageAck,PageRefused>,shape:(u32,&[RowField],bool))->Result<OriginAnswer,&'static str>{
    let value=|row:&Row|crate::row_value(shape,row);
    let page=slot.state();''')
    replace('lib','    let bad = || "a row of another shape";','''    let result=original_row((shape,fields,served_order),row);
    let kinds=probe::hex(&wire::kinds(fields));
    let tags=probe::hex(&wire::tags(row));
    probe::emit(format!("row {shape} {} {} {served_order} {} x{kinds} x{tags}",row.shape,row.version,result.is_ok()));
    result
}
fn original_row((shape,fields,served_order):(u32,&[RowField],bool),row:&Row)->Result<Value,&'static str>{
    let bad = || "a row of another shape";''')
    replace('lib','    let list = match plan','''    let elems=wire::elems(plan);
    let list = match plan''')
    replace('lib','    Ok(slot)\n}', '''    let bytes=elems.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>();
    probe::emit(format!("window {} {} {} {} {}",declaration.shape.0,slot.0,list.0,probe::hex(&code[offset as usize..]),probe::hex(&bytes)));
    Ok(slot)
}''')
    replace('lib','        self.0.measure(&text, size, width)','''        let (tag,raw)=match request.width {
            exact_scene::text::AxisOffer::Definite(w)=>(0,w.to_bits()),
            exact_scene::text::AxisOffer::MinContent=>(1,0),
            exact_scene::text::AxisOffer::MaxContent=>(2,0),
        };
        let sizes=request.runs.iter().flat_map(|r|r.style.font_size.to_bits().to_le_bytes()).collect::<Vec<_>>();
        probe::emit(format!("measure {tag} {raw} {} {} x{}",size.to_bits(),width.to_bits(),probe::hex(&sizes)));
        self.0.measure(&text, size, width)''')
    replace('lib','        if scroll && matches!(verdict, Verdict::Accepted | Verdict::Queued) {','''        let consumes=scroll && matches!(verdict,Verdict::Accepted | Verdict::Queued);
        probe::emit(format!("scroll {scroll} {} {} {consumes}",verdict==Verdict::Accepted,verdict==Verdict::Queued));
        if scroll && matches!(verdict, Verdict::Accepted | Verdict::Queued) {''')
    replace('lib','            let due = std::mem::take(&mut hook.due);','''            let was=hook.due;
            let due = std::mem::take(&mut hook.due);
            probe::emit(format!("debt {was} {due} {}",hook.due));''')
    replace('lib','            let start = exact_origin_state::time::launch_clock();','''            let start = exact_origin_state::time::launch_clock();
            let raw=start.to_bits();''')
    replace('lib','            self.engine.set_boot_clock(start);','''            probe::emit(format!("boot {raw} {}",start.to_bits()));
            self.engine.set_boot_clock(start);''')
    replace('lib','        let verdict = self.engine.apply_origin_writes(ticket, owed, lines, || {','''        let mut restored=false;
        let verdict = self.engine.apply_origin_writes(ticket, owed, lines, || {
            restored=true;''')
    replace('lib','            self.engine.push_log(format!("{what} refused"));\n        }\n        verdict','''            self.engine.push_log(format!("{what} refused"));
        }
        probe::emit(format!("publish {} {restored}",verdict==Verdict::Accepted));
        verdict''')
    replace('paged','        if repeated {','''        #[cfg(test)]
        let clean=page.seed==PageSeed::None;
        #[cfg(not(test))]
        let clean=true;
        if clean {
            let mut tokens=page.seen.iter().collect::<Vec<_>>();
            tokens.sort();
            let mut packed=Vec::new();
            for token in tokens {
                packed.extend((u32::try_from(token.len()).unwrap()).to_le_bytes());
                packed.extend(token.as_bytes());
            }
            probe::emit(format!("cursor {repeated} x{} x{}",probe::hex(&packed),probe::hex(next.token.as_bytes())));
        }
        if repeated {''')
    replace('served','        if rows.kind != TypeKind::List || rows.elem != Some(declaration.shape) {','''        let fits=rows.kind==TypeKind::List && rows.elem==Some(declaration.shape);
        probe::emit(format!("bound {} {} {} {} {fits}",rows.kind==TypeKind::List,rows.elem.is_some(),rows.elem.map_or(0,|v|v.0),declaration.shape.0));
        if rows.kind != TypeKind::List || rows.elem != Some(declaration.shape) {''')
    replace('served','        if let Some((header, _)) = request','''        for (name,_) in &request.headers {
            probe::emit(format!("header {} x{}",name.eq_ignore_ascii_case("Authorization"),probe::hex(name.as_bytes())));
        }
        if let Some((header, _)) = request''')
    replace('lib','        if engine.session() != session {','''        probe::emit(format!("identity {session} {} {}",engine.session(),engine.session()==session));
        if engine.session() != session {''')
    replace('styled','            let sites=&opened.declaration().sites;', '''            probe::emit(format!("column {} {}",links.style_column.is_some(),links.style_column.is_none()));
            let sites=&opened.declaration().sites;''')
