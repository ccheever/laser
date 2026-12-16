pub struct ShaderSnippet {
    #[cfg(not(exact_baked_shaders))]
    name: &'static str,
    #[cfg(not(exact_baked_shaders))]
    source: &'static str,
    info: k::RcShaderSnippet,
    fields: &'static [SnippetField],
}

fn names_bytes(names: &[&str]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for name in names {
        bytes.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
        bytes.extend(name.as_bytes());
    }
    bytes
}

impl ShaderSnippet {
    fn build<T: Data>(
        name: &'static str,
        source: &'static str,
        digest: Option<u64>,
        fields: &'static [SnippetField],
    ) -> Self {
        #[cfg(any(debug_assertions, not(target_arch = "wasm32")))]
        let (tag, names) = match T::shape() {
            Shape::Record(r) => (1, r.fields.iter().map(|f| f.name).collect::<Vec<_>>()),
            _ => (0, vec![]),
        };
        #[cfg(all(not(debug_assertions), target_arch = "wasm32"))]
        let (tag, names) = (2, Vec::<&str>::new());
        let declared = fields.iter().map(|f| f.name).collect::<Vec<_>>();
        let tags = fields.iter().map(|f| f.blend as u8).collect::<Vec<_>>();
        // Static references stay in this wrapper. No renderer ids have been allocated.
        let mut info = k::RcShaderSnippet::default();
        match k::rc_shader_snippet_module(
            tag, &names_bytes(&names), &names_bytes(&declared), &tags,
            source.as_bytes(), digest.is_some(), digest.unwrap_or_default(), &mut info,
        ).unwrap() {
            0 => (),
            1 => panic!("shader snippet `{name}` parameters must be a Data struct"),
            2 => panic!("assertion `left == right` failed: shader snippet `{name}` fields disagree with its Data shape; list {names:?} in that order\n  left: {declared:?}\n right: {names:?}"),
            _ => panic!("invalid shader field representation"),
        }
        Self {
            #[cfg(not(exact_baked_shaders))]
            name,
            #[cfg(not(exact_baked_shaders))]
            source,
            info,
            fields,
        }
    }

    pub fn keyed<T: Data>(name: &'static str, digest: u64, fields: &'static [SnippetField]) -> Self {
        Self::build::<T>(name, "", Some(digest), fields)
    }
    #[cfg(not(exact_baked_shaders))]
    pub fn new<T: Data>(name: &'static str, source: &'static str, fields: &'static [SnippetField]) -> Self {
        Self::module::<T>(name, source, fields)
    }
    #[cfg(not(exact_baked_shaders))]
    pub fn module<T: Data>(name: &'static str, source: &'static str, fields: &'static [SnippetField]) -> Self {
        Self::build::<T>(name, source, None, fields)
    }
    #[cfg(not(exact_baked_shaders))]
    pub fn source(&self) -> &'static str { self.source }
    pub fn fields(&self) -> &'static [SnippetField] { &self.fields[..self.info.count as usize] }
    pub fn digest(&self) -> u64 { self.info.digest }
