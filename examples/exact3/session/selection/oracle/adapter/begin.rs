        let action=k::ses_state_style(0,self.app.is_some()).unwrap();
        if action==7 {
            return compile("the session acts for no app directory, so it holds no source to edit".into());
        }
        let app=self.app.clone().unwrap();
        let saved=self.check_saved_design();
        let checking=k::ses_state_style(action,saved.is_ok()).unwrap();
        if checking==9 {return compile(saved.unwrap_err())}
        let target=crate::edit::StyleTarget {
            test_id,place:selected.as_ref().map(|site| &site.place),expect,
            revision:selected.as_ref().map(|site|site.revision.as_str()),
            component:selected.as_ref().and_then(|site|site.component),
            call:selected.as_ref().and_then(|site|site.call.as_ref()),
        };
        let checked=crate::edit::check_target(&app,target,property,value,None);
        let staging=k::ses_state_style(checking,checked.is_ok()).unwrap();
        if staging==8 {return refused(checked.err().unwrap())}
        let edit=checked.ok().unwrap();
