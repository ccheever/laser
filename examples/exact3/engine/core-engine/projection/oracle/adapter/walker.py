from .install import read,replace

def walker(text):
    text=text.replace('        tables.sides.entries.clone_from(&entries.rows);','')
    text=replace(text,'        for record in numbers.walk(', '            #[cfg(exact_native)]\n            if let Some(tree) = &mut navigation',read('project'))
    text=text.replace('        if self.back_guards && !tables.sides.entries.is_empty() {','''
        tables.sides.entries=entries.projected(&keys);
        if self.back_guards && !tables.sides.entries.is_empty() {''',1)
    text=replace(text,'            // Only an existing mount', '            // The record reads only',read('stage'))
    return text+'\n'+read('reader')+read('walk')
