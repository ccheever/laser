from pathlib import Path

def replace(s,signature,body):
    start=s.index('{',s.index(signature))+1
    end=s.index('\n    }',start)
    return s[:start]+'\n        '+body+s[end:]

def route(s):
    i=s.index("/// An optional look list's projection")
    j=s.index('#[derive(Clone, Copy)]',i)
    s=s[:i]+"pub(crate) type Projected = Box<crate::publish::Rows>;\n"+s[j:]
    s=s.replace('p.state.begin(', 'p.begin(').replace('p.state.prepare()', 'p.prepare()')
    s=s.replace('p.state.reserve()', 'p.reserve()').replace('projected.state.publish(', 'projected.publish(')
    i=s.index('        if let Some(projected) = self.projection.as_mut().filter')
    j=s.index('        self.pending.push(Logged',i)
    s=s[:i]+"""        if let Some(projected) = self.projection.as_mut() {
            projected.record(key.1, at.slot, change == Change::Removed,
                             || self.rows.get(key).unwrap().value.as_any());
        }
"""+s[j:]
    s=s.replace('Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]\npub enum Owner', 'Clone, Debug)]\npub enum Owner')
    s+='\n'+Path(__file__).with_name('segmented.rs').read_text()
    i=s.index('impl TrackValue for f32')
    j=s.index('/// A track behaviour broken',i)
    s=s[:i]+Path(__file__).with_name('typed.rs').read_text()+'\n'+s[j:]
    s=replace(s,'pub fn ordered_ordinal(','''let Self::Instance {scope,key}=self else { return None };
        if channel.len()>u32::MAX as usize {return None;}
        if key.len()>64 {return KeyLoan::new(*scope,key).ordinal(channel);}
        let r=crate::gc::gc_owner_ordered_ordinal(true,key,channel.as_bytes()).unwrap();
        (r!=0).then_some(r as u32)''')
    s=replace(s,'pub fn starts_over(','''cursor_reset(self.serial,self.emptied,since)''')
    s=s.replace('self.serial += 1;', 'self.serial = next_counter(self.serial);')
    s=s.replace('self.epoch += 1;', 'self.epoch = next_counter(self.epoch);')
    s=s.replace('self.log.partition_point(|e| e.serial + 1 < self.serial)',
                'log_boundary(self.log.len(), self.serial, true, |i| self.log[i].serial)')
    s=s.replace('self.log.partition_point(|e| e.serial <= since)',
                'log_boundary(self.log.len(), since, false, |i| self.log[i].serial)')
    assert s.count('log_boundary(')==2 and s.count('next_counter(')==3
    s+='\n'+Path(__file__).with_name('log.rs').read_text()
    s=s.replace('self.changed == serial','crate::gc::gc_looks_before_visible(self.changed,serial).unwrap()')
    s=s.replace('stale || row.born == hint.born','crate::gc::gc_looks_hint(hint.born,row.born,stale,search).unwrap()')
    s=s.replace('any || hint.born == row.born','crate::gc::gc_looks_hint(hint.born,row.born,any,false).unwrap()')
    s=s.replace('old.map_or(self.epoch, |row| row.born)','crate::gc::gc_looks_birth(self.epoch,old.map_or(0,|row| row.born)).unwrap()')
    i=s.index('if row.scope != scope')
    j=s.index('return;',i)
    s=s[:i]+'''if !crate::gc::gc_looks_can_remove(row.scope==scope,self.touched.get(slot).map_or(0,|stamp|stamp.0),self.epoch).unwrap() {
            '''+s[j:]
    i=s.index('match (resolved.added, resolved.changed)')
    j=s.index('        *count += 1;',i)
    s=s[:i]+'''match crate::gc::gc_looks_declaration(resolved.added,resolved.changed,log_kept).unwrap() {
            1 => (&mut delta.added,Some(Change::Added)),
            2 => (&mut delta.changed,Some(Change::Changed)),
            4 => (&mut delta.kept,Some(Change::Changed)),
            0 => (&mut delta.kept,None),
            _ => unreachable!(),
        };
'''+s[j:]
    s=replace(s,'pub fn ease(', 'crate::gc::gc_sampling_exact_track_ease(self as u32,t).unwrap()')
    s=replace(s,'pub fn ends(', 'Tick(crate::gc::gc_looks_deadline(self.start.0,self.ticks,self.phase.bits() as u32).unwrap().tick)')
    s=replace(s,'pub fn deadline(', '''let d=crate::gc::gc_looks_deadline(self.start.0,self.ticks,self.phase.bits() as u32).unwrap();
        d.finite.then_some(Tick(d.tick))''')
    i=s.index('        let words = |tick: Tick|')
    j=s.index('\n}',s.index('    /// What a seeded sample',i))
    s=s[:i]+'''        if _fault==0 {
            if let Some(v)=self.spec().and_then(|spec| self.sample_fields(spec,tick,phase,PRECISE)) {return v;}
        }
        let request=crate::gc::gc_looks_sample_request(self.start.0,tick.0,self.phase.bits() as u32,self.ticks,self.curve as u32,phase,PRECISE,if cfg!(debug_assertions) {_fault as u32} else {4}).unwrap();
        match request.action {
            0 => self.value,
            1 => self.target,
            2 => self.value.__track(self.target,f32::from_bits(request.weight),track_mix),
            3 => panic!("attempt to add with overflow"),
            _ => unreachable!(),
        }
    }'''+s[j:]
    i=s.index('        assert!(',s.index('    fn retarget_with('))
    j=s.index('        Track {',i)
    s=s[:i]+'''        let fault=if cfg!(debug_assertions) {_fault as u32} else {0};
        if fault==0 {
            if let Some(spec)=self.spec() {return self.splice_fields(spec,now,phase,target,ticks);}
        }
        let decision=crate::gc::gc_looks_retarget_check(ticks,false,fault).unwrap();
        let decision=if decision==2 {
            crate::gc::gc_looks_retarget_check(ticks,target.is_finite(),fault).unwrap()
        } else {decision};
        match decision {
            0 => (),
            1 => panic!("a track retarget needs at least one tick; pass a positive duration"),
            2 => panic!("a track retarget needs a finite target; pass a value with finite fields"),
            _ => unreachable!(),
        }
'''+s[j:]
    s=s.replace('self.0.as_ref().and_then(Look::until)', 'self.0.as_ref().map_or_else(|| __look_until(false,0,&[]), Look::until)')
    s+='\n'+Path(__file__).with_name('operations.rs').read_text()
    return lifecycle(s.replace('use crate::sampling;',''))

def lifecycle(s):
    here=Path(__file__).parent
    a=s.index("    /// Insertion epoch:")
    b=s.index("\n}",a)
    s=s[:a]+'''    life: GcLooksLife,
    before: Option<Box<dyn LookValue>>,'''+s[b:]
    s=s.replace('row.scope','scope_out(row.life.scope)')
    s=s.replace('matches: Vec<Arrival>', 'matches: Vec<GcLooksArrival>')
    s=s.replace('touched: Vec<(u64, Option<(u32, u32)>)>', 'touched: Vec<GcLooksStamp>')
    s=s.replace('stamp|stamp.0', 'stamp|stamp.epoch')
    s=s.replace('self.touched.resize(insert + 1, (0, None));',
                'self.touched.resize(insert + 1, GcLooksStamp::default());')
    s=s.replace('self.touched[insert] = (self.epoch, scope);',
                'crate::gc::gc_looks_touch(&mut self.touched[insert],self.epoch,&scope_in(scope),false).unwrap();')
    s=s.replace('self.touched[resolved.slot] = (self.epoch, claim);',
                'crate::gc::gc_looks_touch(&mut self.touched[resolved.slot],self.epoch,&scope_in(claim),true).unwrap();')
    s=replace(s,'pub(crate) fn claimed(','''// Lend a window containing the requested slot even above u32::MAX.
        let start=slot.min(self.touched.len());
        let marks=&self.touched[start..];
        scope_out(crate::gc::gc_looks_claimed(&marks[..marks.len().min(u32::MAX as usize)],0,self.epoch).unwrap())''')
    a=s.index('                let adjacent = next')
    b=s.index('\n            });',a)
    s=s[:a]+'''                matches.push(crate::gc::gc_looks_arrive(
                    slot as u64, exists,
                    before.is_some_and(|(k,_)| k.0==key.0), next.is_some_and(|(k,_)| k.0==key.0),
                    &before.map_or_else(GcLooksStamp::default,|(_,row)| row.life.scope),
                    &next.map_or_else(GcLooksStamp::default,|(_,row)| row.life.scope),
                ).unwrap());'''+s[b:]
    s=replace(s,'pub(crate) fn arrival(','''let found=self.matches[i];
        Arrival { slot: found.slot as usize, exists: found.exists!=0, owner: scope_out(found.owner) }''')
    s=replace(s,'fn previous_buffer(', 'self.buffer_for(Some(row),&*row.value,true,false)')
    a=s.index('        let spare = if late_clone')
    b=s.index('        let insert = slot',a)
    s=s[:a]+'''        let spare=self.buffer_for(old,value,changed,late_clone);
'''+s[b:]
    s=replace(s,'pub(crate) fn publish(', (here/'commit.rs').read_text().strip())
    return s+'\n'+(here/'life.rs').read_text()
