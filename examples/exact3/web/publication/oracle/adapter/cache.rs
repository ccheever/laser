#[derive(Default)]
pub struct DevSession {
    compiler: contract::CompileSession,
    dev: publication::WebDevSession,
    assets: Option<std::sync::Arc<crate::assets::Cache>>,
}

impl DevSession {
    pub fn build_observed(&mut self, options: &Build) -> (Envelope, Vec<PathBuf>) {
        self.call(options, true)
    }

    fn call(&mut self, options: &Build, observed: bool) -> (Envelope, Vec<PathBuf>) {
        let mut job=publication::web_publication_cached(publication_options(options), observed, &mut self.dev).unwrap();
        assert!(job.phase==1);
        let mut assets=[None,self.assets.take()][job.assets as usize].take();
        let measure=[Measure::ExactBrotli,Measure::RawOnly][job.measure as usize];
        let mut run=|session:&mut contract::CompileSession|build_cached(options,session,measure,&mut assets);
        let (result,paths)=if job.observe {
            self.compiler.observe_source_paths(run)
        } else {
            (run(&mut self.compiler),Vec::new())
        };
        assert!(publication::web_publication_release_cache(&mut job,&mut self.dev,result.exit_code as u32,
            assets.is_some()).unwrap());
        self.assets=[None,assets][self.dev.assets as usize].take();
        (result,paths)
    }
}

pub fn build_dev(options:&Build, dev:&mut DevSession) -> Envelope {
    dev.call(options,false).0
}

pub fn build_in_session(options:&Build, session:&mut contract::CompileSession, measure:Measure) -> Envelope {
    build_cached(options,session,measure,&mut None)
}
