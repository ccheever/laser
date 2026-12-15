
#[test]
fn journal_vectors(){
    use exact_game_scenario::JournalEntry as Entry;
    for (topic,source) in [("roar",None),("roar",Some(entity())),("wrong",None),("pulse",None),("late",None),
        ("roar",Some(exact_game_core::Entity{generation:entity().generation+1,..entity()}))] {
        let cue=topic!="pulse" && topic!="late";
        for n in [1,10] {
            let range=JournalRange::SinceLastStep;
            let expect=if cue {Expect::cue(topic,source,n,range)}else{Expect::message(topic,n,range)};
            let report=Scenario::new("journal",base_start(Args{rollback_cues:true})).step(Step::advance(n as u64))
                .expect(expect).run::<TestGame>();
            let rows=observed_rows(report.journal().iter().filter_map(|e|match e{
                Entry::Cue{kind,cue:key,..} if cue=>Some((kind.as_str(),key.key.source)),
                Entry::Message(m) if !cue=>Some((m.topic.as_str(),None)),
                _=>None,
            }));
            let mut row=vec![report.lines[1].status as u8,n as u8];
            row.extend(observed_rows(std::iter::once((topic,source))));
            row.extend(rows);
            record_vector("journal",&row);
        }
    }
}
