        use crate::k::*;
        let mut flow = AwProjection::default();
        let mut completed = false;
        loop {
            completed = match aw_project(&mut flow, completed).unwrap() {
                0 => break,
                op @ (1 | 6) => {
                    let cues = match op {
                        1 => self.inner.take_haptics(),
                        _ => self.surface.as_mut().unwrap().take_haptics(self.inner.session().sim().unwrap()),
                    };
                    let count = cues.len() as u64;
                    let publish = aw_notify(count, 0, false).unwrap();
                    if publish {
                        let mut queue=self.sides.haptics.lock().unwrap_or_else(|e|e.into_inner());
                        let n=aw_cues(queue.len() as u64, count).unwrap();
                        queue.extend(cues.into_iter().take(n as usize));
                    }
                    publish
                }
                2 => self.surface.is_some(),
                3 => self.inner.session().sim().is_some(),
                4 => {
                    let json=self.surface.as_mut().unwrap().record(self.inner.session().sim().unwrap());
                    let n=json.as_ref().map_or(0,String::len) as u64;
                    match aw_refresh(&mut self.publication,json.is_some(),n).unwrap() {
                        0 => false,
                        1 => { self.pending_record=json; true }
                        2 => { self.pending_record=None; true }
                        _ => unreachable!(),
                    }
                }
                5 => {
                    let mut anchors=self.surface.as_mut().unwrap().anchors(self.inner.session().sim().unwrap(),
                        [self.viewport.x,self.viewport.y]);
                    anchors.truncate(aw_anchors(anchors.len() as u64).unwrap() as usize);
                    if aw_changed(&self.last_anchors,&anchors) {
                        self.last_anchors=anchors.clone();
                        *self.sides.anchors.lock().unwrap_or_else(|e|e.into_inner())=Some(anchors);
                    }
                    false
                }
                7 => { (self.sides.wake)(); false }
                _ => unreachable!(),
            };
        }
