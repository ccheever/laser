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
    j=s.index('        if fraction <=',i)
    s=s[:i]+'''        let fraction=crate::gc::gc_looks_fraction(self.start.0,tick.0,self.phase.bits() as u32,self.ticks,self.curve as u32,phase,PRECISE,_fault as u32).unwrap();
'''+s[j:]
    i=s.index('    /// What a seeded sample')
    s=s[:i]+s[s.index('\n}',i):]
    return s.replace('use crate::sampling;','')
