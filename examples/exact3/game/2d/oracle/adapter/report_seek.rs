            let mut cursor=[0;4];
            let mut reply=0;
            let held=loop {
                let action=crate::g2::g2_report_seek(scope.rows.len().try_into().unwrap(),reply,&mut cursor).unwrap();
                match action {
                    1=>{
                        let h=&scope.rows[cursor[2] as usize];
                        reply=match h.owner.cmp(posed.owner) {
                            std::cmp::Ordering::Less=>1,
                            std::cmp::Ordering::Greater=>2,
                            std::cmp::Ordering::Equal if h.payload!=posed.record.payload=>3,
                            _=>4,
                        };
                    }
                    2=>break &scope.rows[cursor[2] as usize],
                    3=>panic!("drawn generation retained"),
                    _=>unreachable!(),
                }
            };
