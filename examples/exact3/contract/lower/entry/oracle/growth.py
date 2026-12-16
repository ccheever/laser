"""Cap each allocation at the last length representable by the slice."""
import re
def project(s):
    s=re.sub(r'crate::tags::record\("[a-z_]+"\);','',s)
    s=s.replace('''let names = std::cell::OnceCell::<Vec<u8>>::new();''','''let mut keys = Vec::new();
    for decl in fns {
        keys.extend(u32::try_from(decl.name.len()).unwrap().to_le_bytes());
        keys.extend(decl.name.as_bytes());
    }''')
    s=re.sub(r'let keys = names.get_or_init\(\|\| \{.*?\n        \}\);','let keys = &keys;',s,flags=re.S)
    s=re.sub(r'(\w+)\.len\(\)\.checked_mul\(2\)\.unwrap\(\)( - 1)?',
        lambda m:'{ let old='+m[1]+'.len(); assert!(old<u32::MAX as usize); (old.saturating_mul(2)'+(m[2] or '')+').min(u32::MAX as usize) }',s)
    return s
