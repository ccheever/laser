                    let source=k::ce_publish_pair_source(true,true,true,rev.header.whole,
                        !rev.removals.is_empty(),self.view.scene.acknowledged_tables().is_some(),
                        self.view.last.is_some()).unwrap();
                    let held=match source {
                        1=>self.view.last.as_ref().map(|last|(&last.tables,Some(&last.rows))),
                        2=>self.view.scene.acknowledged_tables().map(|t|(t,None)),
                        _=>None
                    };
                    if let Some((held,rows))=held {
                        let list_parents=self.virtualized_list_node_ids_with(&numbers);
                        self.attach_row_pairs(held,rows,&self.view.numbers,&list_parents,rev);
                    }
