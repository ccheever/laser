from pathlib import Path
here=Path(__file__).parent

def change(s, start, end, body):
    i=s.index(start)
    return s[:i]+body+s[s.index(end,i):]

def chains(s):
    s=change(s, '    /// The next world record', '\n}', '')
    s=change(s, '    pub(crate) fn find(&self, key:', "    /// How many records a scope",
             (here/'find.rs').read_text()+'\n')
    s=s.replace('by_entity: Vec<u32>', 'by_entity: EntityIndex').replace('by_entity: Vec::new()', 'by_entity: EntityIndex::default()')
    s=s.replace('self.by_entity.iter()', 'self.by_entity.heads.iter()').replace('at = row.next;', 'at = self.by_entity.links[at as usize].next;')
    s=s.replace('let (index, pose, placed, next)', 'let (index, pose, placed)')
    s=change(s,'                let next = self.rows[index as usize]', '            }\n            None =>', '                (index, record.pose, placed)\n')
    s=s.replace('let next = Self::link(', 'Self::link(').replace('(index, pose, false, next)','(index, pose, false)')
    s=s.replace('            next,\n        });','        });')
    s=change(s,'    /// The clip slot encoded on', '    /// The pose slot of the record', '')
    s=s.replace('keys: OrderedMap<Key, u32>', 'keys: Directory').replace('keys: OrderedMap::new()', 'keys: Directory::default()')
    s=s.replace('self.keys.comparisons()', 'self.keys.probes.get()')
    s=s.replace('Self::link(&mut self.keys,', 'Self::link(&self.rows, &mut self.keys,')
    s=s.replace('self.keys.keys().filter(|key| key.0.is_none()).cloned()', 'self.scoped_keys(None,false,&mut 0)')
    s=change(s, '        let scope = Some(view);', "    /// The world's records of entities", """        self.scoped_keys(Some(view),cfg!(debug_assertions) && walk,visits)
    }

""")
    s=s.replace('let (from, mut at) = (keys.len(), head);','let mut at=head; let mut parts=Directory::default();')
    s=s.replace('keys.insert(from + keys[from..].partition_point(|k| *k < key), key);','parts.insert(&self.rows,&key,at);')
    s=s.replace('at = self.by_entity.links[at as usize].next;\n            }','''at = self.by_entity.links[at as usize].next;
            }
            keys.extend(parts.keys.iter().map(|k| {
                let row=self.rows[k.slot as usize].as_ref().unwrap();
                (None,row.owner.clone(),row.part)
            }));''')
    return s+'\n'+(here/'chains.rs').read_text()+'\n'+(here/'directory.rs').read_text()

def state(s):
    s=change(s,'    ordered_by_pose: bool,','\n}', '    state: k::RcRowState,')
    s=change(s,'    /// What `writes` moves','    /// The index of a key', '')
    s=s.replace('            row.ordered_by_pose,','            k::rc_store_watch(&mut row.state).unwrap(),')
    s=s.replace('        row.watched = true;\n','')
    s=s.replace('is_some_and(|r| r.ordered_by_pose)','is_some_and(|r| r.state.ordered != 0)')
    s=change(s,'        let record = Record {','        marked += self.records.set', (here/'set.rs').read_text())
    s=change(s,'            ordered_by_pose: ordered,','        });\n        marked','            state,\n')
    s=s.replace('self.revision = self.revision.wrapping_add(1);','self.revision=k::rc_store_revision(self.revision,1,false).unwrap();')
    s=s.replace('        if self.track_poses {','''        let events=k::rc_store_remove(row.state,self.track_poses).unwrap();
        if events&1!=0 {''').replace('if row.ordered_by_pose {','if events&2!=0 {')
    s=change(s,'        if scope.is_none() {\n            self.pending_world.push', '            let sk = ScopeKey(scope);','''        // A world notification may already be stale. Resolve it only at drain.
        let mut world=k::RcRowState::default();
        let state=if scope.is_some() {
            &mut self.rows[index as usize].as_mut().expect("a subscribed record").state
        } else {
            &mut world
        };
        let request=k::rc_store_queue(state,scope.is_some()).unwrap();
        if request==1 {
            self.pending_world.push((index,*pose));
        }
        if request==2 {
''')
    s=change(s, '            row.pending_view = false;', '            let current = pose(row.record.pose);', '')
    for indent,view in [(' '*16,'false'),(' '*12,'true')]:
        start='self.revision = self.revision.wrapping_add(row.watched' if view=='false' else 'if !row.pending_view {'
        s=change(s,indent+start,indent+'    continue;\n'+indent+'}\n',
            indent+f'let actions=k::rc_store_reorder(&mut row.state,{view},serial).unwrap();\n'+
            indent+'self.revision=k::rc_store_revision(self.revision,(actions&1).into(),false).unwrap();\n'+
            indent+'if actions&2==0 {\n')
    s=s.replace('if sort == u64::MAX {','let decision=k::rc_store_sort(row.record.sort,sort).unwrap(); if decision==221 {')
    s=s.replace('if sort == row.record.sort {','if decision==0 {')
    s=s.replace('self.revision.wrapping_add(self.revised(writes))',
                'k::rc_store_revision(self.revision,writes,self.seeded(RenderFault::RekeyUnrevised)).unwrap()')
    return s
