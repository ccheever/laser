// Timed region starts from owned copies of the same commands on each arm.
// Build this test inside the original subset module so the installed body
// can use Selection's private fields without modifying the reference.
mod measured {
    use super::*;
    use std::{hint::black_box,time::Instant};
    use crate::hourly::Tier;
    mod binding {include!("dispatch.rs");}
    use binding::ffi::*;
    fn hit(_: &str) {}
    include!("catalog.rs");
    include!("pick.rs");

    impl Selection {
        fn installed(mut self,units:&Units,platform:Platform,only:&[String])->Result<Self,String> {
            // INSTALLED_SELECTION
        }
    }

    #[test]
    fn lo_dispatch_selection_cost() {
        let repo=crate::tests::Repo::new();
        repo.write_units(include_str!("dispatch_rows.txt"));
        let mut units=Units::load(repo.directory.path(),None).unwrap();
        let mut u=Unit::default();
        let mut commands=vec![];
        units.units.clear();
        for k in 0..128 {
            u.id=format!("row-{k:03}");
            u.check=format!("true #{k}");
            u.publishes=(k<16).then(||format!("cache-{k}"));
            u.prebuilt=if k<16 {vec![]} else {vec![format!("cache-{}",k%16)]};
            let mut c=Command::default();
            c.command=u.check.clone();
            c.units.push(u.id.clone());
            units.units.push(u.clone());
            commands.push(c);
        }
        let only:Vec<_>=(16..128).step_by(5).map(|j|units.units[j].id.clone()).collect();
        let run=|which:usize| {
            let selection=Selection::tiered(black_box(&commands).clone(),Tier::All);
            let (catalog,ids)=(black_box(&units),black_box(&only));
            let answer=if which==1 {selection.installed(catalog,Platform::Macos,ids)}
                       else {selection.select(catalog,Platform::Macos,ids)};
            black_box(answer.unwrap())
        };
        let reference=run(0);
        let k=run(1);
        assert_eq!(k.commands.len(),39);
        assert!(k.commands.iter().map(|c|&c.command).eq(reference.commands.iter().map(|c|&c.command)));
        assert_eq!(k.subset.as_ref().unwrap().flags,reference.subset.as_ref().unwrap().flags);
        assert_eq!(k.subset.unwrap().units,reference.subset.unwrap().units);
        let (w,text)=catalog(&units);
        println!("LO_INPUT {} {} {}",w.len()*8,text.len(),std::mem::size_of::<Command>());
        for round in 0..24 {
            let mut times=[0;3];
            for offset in 0..3 {
                let arm=(round+offset)%3;
                let start=Instant::now();
                for _ in 0..64 {drop(run(arm));}
                times[arm]=start.elapsed().as_nanos();
            }
            if round>=3 {println!("LO_PAIR {round},{},{},{}",times[0],times[1],times[2]);}
        }
    }
}
