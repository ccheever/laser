from discovery import replace
from payload import section

def catalogue(s):
    s=replace(s,'struct Entry {',"""fn entry_words(entry:&Entry)->std::borrow::Cow<'_,[String]>{
    std::borrow::Cow::Borrowed(&entry.args)
}
struct Entry {""")
    s=replace(s,'let outcomes = recipe_runner::run(&catalogue.entries, jobs, |entry, jobs| {','let outcomes=recipe_runner::indexed(&catalogue.entries,jobs,|slot,entry,jobs| {')
    s=section(s,'            let directory = args\n','                .display()', '''            let (directory,name)=recipe_runner::directory(entry)?;
            args[directory]=generation.join(name)
''')
    s=replace(s,'        let hit = if let Some(store) = &store_publication {','''        let mut row=[ci::AtRecipeOutcome::default()];
        if let Some(store)=&store_publication {''')
    s=replace(s,'            if !hit && !unkeyable {','''            let decision=ci::at_catalogue_audit(slot,hit,unkeyable,true,&mut row).unwrap();
            assert_ne!(decision,0);
            if decision==2 {''')
    s=section(s,'''            hit
        } else {
            store::build_into''','    // The catalogue stamp', '''        } else {
            store::build_into(&copy, build)?;
            assert_eq!(ci::at_catalogue_audit(slot,false,unkeyable,false,&mut row).unwrap(),1);
        }
        Ok(row[0])
    })?;
    let (workers,rows):(Vec<_>,Vec<_>)=outcomes.into_iter().unzip();
    let mut totals=[ci::AtCatalogueTotals::default()];
    if !ci::at_catalogue_totals(private,catalogue.entries.len().try_into().unwrap(),&rows,&workers,&mut totals).unwrap(){
        return Err("incomplete archive publication".into());
    }
    let hits=totals[0].hits as usize;
    private=totals[0].private!=0;
''')
    return s
