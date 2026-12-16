from pathlib import Path
import shutil

def stage(src,work):
    walk=(src/'forma_walk.rs').read_text()
    scrub=(src/'forma_scrub.rs').read_text()
    body=walk[walk.index('enum Fresh {'):walk.index('/// The app\'s Contract sources as one walk')]
    body+='impl Walk {\n'+walk[walk.index('    fn fresh(&mut self,'):walk.index('\nimpl Server {')]
    body+='''
impl Proposal {
    fn touched(&self,planned:&Planned,was:Option<Option<Vec<String>>>,now:Option<Option<Vec<String>>>)->(bool,Vec<String>){
'''
    body+=scrub[scrub.index('        let mut touched: Vec<&str>'):scrub.index('        let names = |text: &str|')]
    body+=scrub[scrub.index('        let mut every = false;'):scrub.index('        if let (Some(chains), Some((path, folding)), false)')]
    body+='        (every,touched.into_iter().map(String::from).collect())\n    }\n}\n'
    (work/'observed_body.rs').write_text(body)
    shutil.copy('oracle/observations.rs',work)
