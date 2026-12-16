        #[cfg(exact_native)]
        let dialogs=self.dialog_updates.len() as u32;
        #[cfg(not(exact_native))]
        let dialogs=0;
        let positions=self.items.iter().map(|(p,_)|u32::try_from(*p).unwrap()).collect::<Vec<_>>();
        let mut actions=[0;4];
        let n=ce_bindings::ce_projection_install(dialogs,last.tables.items.len() as u32,
            removals.len() as u32,&positions,&mut actions).unwrap();
        assert_ne!(n,0);
        let mut rows=Some(rows);
        #[cfg(exact_native)]
        let mut updates=self.dialog_updates.into_iter();
        for action in &actions[..n as usize] {
            match *action {
                #[cfg(exact_native)]
                1=>for (node,entry) in updates.by_ref(){last.dialogs.apply(node,entry);},
                2=>for (at,item) in &self.items{last.tables.items[*at].node=item.node;},
                3=>for r in removals{crate::carried::remove_table_key(&mut last.tables.sides,r.table,r.key);},
                4=>crate::carried::merge_sides(&mut last.tables.sides,rows.take().unwrap()),
                _=>unreachable!()
            }
        }
