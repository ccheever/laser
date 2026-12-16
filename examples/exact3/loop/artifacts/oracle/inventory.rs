// Supplemental harness only. Keep the integrated tests untouched.
mod inventory_replay {
// HELPERS
    use std::cell::Cell;
    thread_local! {
        static COUNT:Cell<usize>=const {Cell::new(0)};
        static HIT:Cell<usize>=const {Cell::new(0)};
        static PENDING:Cell<bool>=const {Cell::new(false)};
    }
    fn fixed(source:&str,p:&regex::Regex)->Vec<String>{
        PENDING.set(true);
        let hits=super::compare(source,p,false);
        PENDING.set(false);
        COUNT.set(COUNT.get()+1);
        HIT.set(HIT.get()+hits.len());
        hits
    }
// FIXTURES
    pub(super) fn exercise(root:&Path)->Vec<(usize,usize)>{
        let mut totals=vec![];
        let mut record=||{
            assert!(!PENDING.get());
            let n=COUNT.replace(0);
            assert!(n>0);
            totals.push((n,HIT.replace(0)));
        };
        tool_path_audit_refuses_every_profile_seed_through_the_inventory();
        record();
        tool_path_audit_refuses_an_extra_lookup_in_an_excepted_file();
        record();
        tool_path_audit_refuses_exception_growth_before_main_has_the_table();
        record();
        // The stock audit fails after scanning the table. Compare
        // every input up to that assertion, including files with no hits.
// READS
            fixed(source,&pattern);
        }
        assert!(findings.is_empty(),"{findings:?}");
        record();
        totals
    }
}
pub(super) fn inventory(root:&std::path::Path){
    let totals=inventory_replay::exercise(root);
    let path=std::path::PathBuf::from(std::env::var_os("ART_DIR").unwrap());
    std::fs::write(path.join("inventory.json"),serde_json::to_vec(&totals).unwrap()).unwrap();
}
