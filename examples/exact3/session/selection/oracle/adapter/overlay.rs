        let candidate=crate::edit::stage(&edit);
        let overlay=k::ses_state_style(staging,candidate.is_ok()).unwrap();
        if overlay==9 {return compile(candidate.err().unwrap())}
        let staged=candidate.ok().unwrap();
        let tags=self.between.iter().map(|(_,entry)|match entry.call(){
            Some(Op::Studio{op:exact_studio::api::Op::Edit{..},..})=>4,_=>0,
        }).collect::<Vec<_>>();
        let replay_design=k::ses_style_design(&tags,self.design.is_some(),self.kept.is_some()).unwrap();
        let mut session=contract::CompileSession::new();
        session.set_contract_overlays(vec![(edit.path.clone(),edit.after.clone())]);
        let saved_design=if replay_design {
            Some(String::from_utf8(self.kept.as_ref().unwrap().0.clone())).transpose()
        } else { Ok(None) };
        let rebuild=k::ses_state_style(overlay,saved_design.is_ok()).unwrap();
        if rebuild==9 {return compile(format!("Read the opening app.forma: {}",saved_design.unwrap_err()))}
        if let Some(text)=saved_design.unwrap() {
            session.set_design_overlay(Some((self.design.clone().unwrap(),text.into())));
        }
        let result=self.rebuild_with_session(self.journal.len(),self.between.len(),None,
            Some((staged,replay_design)),Some(&mut session));
        match k::ses_state_style(rebuild,result.is_ok()).unwrap(){
            9=>return compile(result.err().unwrap().message),
            6=>{},
            _=>unreachable!(),
        }
