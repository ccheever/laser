def replace(s,signature,body):
    start=s.index('{',s.index(signature))+1
    end=s.index('\n    }',start)
    return s[:start]+'\n        '+body+s[end:]

def route(s):
    s=replace(s,'pub fn ordered_ordinal(','''let Self::Instance {key,..}=self else { return None };
        let r=crate::gc::gc_owner_ordered_ordinal(true,key,channel.as_bytes()).unwrap();
        (r!=0).then_some(r as u32)''')
    s=replace(s,'pub fn starts_over(','''crate::gc::gc_looks_starts_over(self.serial,self.emptied,since).unwrap()''')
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
    s=s[:i]+'''        let request=crate::gc::gc_looks_sample_request(self.start.0,tick.0,self.phase.bits() as u32,self.ticks,self.curve as u32,phase,PRECISE,_fault as u32).unwrap();
        match request.action {
            0 => self.value,
            1 => self.target,
            2 => self.value.lerp(self.target,f32::from_bits(request.weight)),
            _ => unreachable!(),
        }
    }'''+s[j:]
    i=s.index('        assert!(',s.index('    fn retarget_with('))
    j=s.index('        Track {',i)
    s=s[:i]+'''        let finite=ticks==0 || _fault==3 || target.is_finite();
        match crate::gc::gc_looks_retarget_check(ticks,finite,_fault as u32).unwrap() {
            0 => (),
            1 => panic!("a track retarget needs at least one tick; pass a positive duration"),
            2 => panic!("a track retarget needs a finite target; pass a value with finite fields"),
            _ => unreachable!(),
        }
'''+s[j:]
    return s.replace('use crate::sampling;','')
