        let mut node=None;
        let mut answer=Ok(Vec::new());
        let mut action=0;
        loop {
            action=k::ses_select_show(action,target.is_some(),node.is_some(),answer.is_ok()).unwrap();
            match action{
                1=>answer=self.engine.screen(),
                2=>if let Ok(Answered::Node(id))=self.engine.sync(Question::Find{test_id:target.clone().unwrap()}){node=id},
                3=>answer=match self.engine.sync(Question::Text{node:node.unwrap()}){
                    Ok(Answered::Texts(texts))=>Ok(texts),
                    other=>Err(format!("the node did not answer its texts: {other:?}")),
                },
                4=>self.absorb(None),
                5=>return Ok(Some((answer?,self.select(Query::Current)?))),
                6=>return Ok(None),
                7=>return Err(answer.unwrap_err()),
                _=>unreachable!(),
            }
        }
    }
