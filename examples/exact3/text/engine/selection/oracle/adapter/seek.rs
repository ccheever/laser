            let mut seek=engine_k::te_selection_seek(p.breaks.len().try_into().unwrap(),
                self.break_cursor.try_into().unwrap()).unwrap();
            while seek.low<seek.high {
                let i=seek.index as usize;
                let prev=i.checked_sub(1).map_or(0,|j|p.breaks[j].byte());
                assert!(engine_k::te_selection_break(&mut seek,byte.try_into().unwrap(),
                    prev.try_into().unwrap(),p.breaks[i].byte().try_into().unwrap()).unwrap());
            }
            let base_idx=seek.index as usize;
