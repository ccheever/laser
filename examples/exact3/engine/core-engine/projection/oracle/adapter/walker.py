from .install import read,replace

def walker(text):
    text=replace(text,'        for record in numbers.walk(', '            #[cfg(exact_native)]\n            if let Some(tree) = &mut navigation',read('project'))
    text=text.replace('        if self.back_guards && !tables.sides.entries.is_empty() {','''
        for ((entry,_),v) in tables.sides.entries.values_mut().zip(visits.chunks_exact(3)) {
            entry.node=v[1] as u32;
            entry.outlet=v[2] as u32;
        }
        if self.back_guards && !tables.sides.entries.is_empty() {''',1)
    text=replace(text,'            // Only an existing mount', '            // The record reads only',read('stage'))
    return text+'\n'+read('reader')+read('walk')
