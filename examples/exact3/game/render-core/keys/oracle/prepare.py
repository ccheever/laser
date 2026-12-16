from pathlib import Path
here=Path(__file__).resolve().parent/'adapter'

def install(src):
    path=src/'keys.rs'
    s=path.read_text()
    s=s[:s.index('/// A selection as a refusal')]+(here/'builder.rs').read_text()+s[s.index("/// A game's table"):]
    s=s[:s.index('impl ShaderKeys {')]+(here/'table.rs').read_text()+s[s.index('/// The refusal of shader text'):]
    s=s.replace('exact_game_core::data::fnv1a(text.as_bytes())','k::rc_text_digest(text.as_bytes()).unwrap()')
    s=s.replace('exact_gpu_manifest::shader_text_key(text)','''let mut key=[0;32];
    assert!(k::rc_text_key(text.as_bytes(),&mut key).unwrap());
    ShaderKey(key)''')
    s=s.replace('const MAGIC: &[u8; 8] = b"EXGSKEY1";','use crate::rc_native as k;')
    start=s.index('pub(crate) fn undeclared(')
    s=s[:s.index('    format!(',start)]+'    registration_diagnostic(5, name)\n'+s[s.index('\n}',start)+1:]
    path.write_text(s.replace('pub(crate) const DISPLAYED_TICK: u32 = u32::MAX;', 'const _: u32 = u32::MAX;'))
    path=src/'shader.rs'
    s=path.read_text()
    path.write_text(s[s.index('/// A shader the renderer'):s.index('#[cfg(not(exact_baked_shaders))]\nimpl Shader')]+(here/'shader.rs').read_text())
    path=src/'snippet.rs'
    s=path.read_text()
    s=s[:s.index('pub struct ShaderSnippet')]+(here/'layout.rs').read_text()+(here/'snippet.rs').read_text()
    path.write_text(s+'\nuse crate::rc_native as k;\n')
    path=src/'keyed.rs'
    s=path.read_text()
    start=s.index('pub(crate) fn unrecorded(')
    s=s[:s.index('    format!(',start)]+'    crate::keys::registration_diagnostic(6, name)\n'+s[s.index('\n}',start)+1:]
    s=s[:s.index('            let slot = self.slots.iter().find')]+'''            for slot in &self.slots {
                let n=k::rc_shader_origin(slot.shader.text.as_bytes(),source.as_bytes(),slot.registered.shader.as_bytes()).unwrap();
                if n == -2 {return None}
                if n >= 0 {return Some((slot.shader.name,usize::try_from(n).unwrap()))}
            }
            None
'''+s[s.index('        }\n        #[cfg(exact_baked_shaders)]'):]
    s=s[:s.index('    keys: ShaderKeys,')]+"""    state: k::RcPreparedKeys,
    image: Vec<u8>,
"""+s[s.index('}',s.index('    keys: ShaderKeys,')):]
    s=s[:s.index('    pub fn prepare_shader_keys')]+(here/'prepared.rs').read_text()+'\n'+s[s.index('    /// Whether a producer attached'):]
    s=s.replace('if !self.slots.is_empty() {','if !k::rc_record_selections(self.producer_of.next() as u64).unwrap() {')
    s=s[:s.index('    let mut words = registered.selection')]+'''    let input=registered.selection.as_ref()?;
    let timed=registered.time.is_some();
    let mut words=vec![0;usize::try_from(u32::try_from(input.len()).unwrap().checked_add(2).unwrap()).unwrap()];
    let range=k::RcSelection{name: 1,words: 0,count: input.len().try_into().unwrap()};
    let n=k::rc_selected_words(range,input,timed,&mut words).unwrap();
    assert!(n<=words.len() as u64);
    words.truncate(usize::try_from(n).unwrap());
'''+s[s.index('    let name = registered.name.to_string();'):]
    s=s.replace('    if !registered.record {','''    let action=k::rc_key_registration(registered.record,registered.pixel.is_some(),registered.selection.is_some()).unwrap();
    if action==1 {''').replace('if registered.pixel.is_some() {','if action==2 {')
    path.write_text(s+'\nuse crate::rc_native as k;\n')

    path=src/'poses.rs'
    s=path.read_text()
    start=s.index('impl Runs {')
    path.write_text(s[:start]+s[start:].replace('    pub fn above(', '    #[cfg(test)]\n    pub fn above(',1)
                    .replace('    pub fn give(', '    #[cfg(test)]\n    pub fn give(',1))
    path=src/'view.rs'
    s=path.read_text().replace('use exact_game_core::math::{tan, Lerp, Vec3};',
        'use exact_game_core::math::Vec3;\n#[cfg(test)] use exact_game_core::math::{tan, Lerp};')
    path.write_text(s)
