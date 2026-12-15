from pathlib import Path
import shutil, os
tree=Path(os.environ['RUST_TREE'])
work=Path(os.environ['CARGO_TARGET_DIR'])/'engine-origin'
stage=work/'mirror'
crate=stage/'engine/origin'
src=crate/'src'
def base():
    if not stage.exists():
        shutil.copytree(tree,stage,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    for name in 'lib links hook served paged styled development catalog'.split():
        shutil.copyfile(tree/f'engine/origin/src/{name}.rs',src/f'{name}.rs')
    for f in ['build.rs','src/probe.rs','src/wire.rs']:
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
    replace('paged','    let decoded = Decoded(&value, served::Seed::None);','    let decoded = Decoded(&value, served::Seed::None);')
    replace('paged','    let rows = match served.convert_ranked {','''    #[cfg(test)]
    let unseeded = page.seed == PageSeed::None;
    #[cfg(not(test))]
    let unseeded = true;
    if unseeded {observe(0);}
    let rows = match served.convert_ranked {''')
