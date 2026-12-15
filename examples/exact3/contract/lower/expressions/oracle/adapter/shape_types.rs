use crate::{LowerError, Lowerer};
use contract_syntax::{File, ModuleKind};
use contract_types::Ty;

pub(crate) fn project(file: &File) -> (Vec<u8>, Vec<u32>, Vec<u32>, Vec<u32>) {
    let mut text = vec![];
    let mut range = |name: &str| {
        let start = u32::try_from(text.len()).unwrap();
        text.extend(name.as_bytes());
        [start, u32::try_from(name.len()).unwrap()]
    };
    let mut shapes = vec![];
    for s in &file.shapes {
        shapes.extend(range(&s.name));
    }
    let mut modules = vec![];
    let mut words = vec![];
    for m in &file.modules {
        modules.extend([u32::from(m.kind == ModuleKind::Event), u32::from(!m.options.is_empty())]);
        modules.extend(range(&m.name));
        modules.extend([u32::try_from(words.len()/2).unwrap(), u32::try_from(m.words.len()).unwrap()]);
        for w in &m.words {
            words.extend(range(&w.platform));
        }
    }
    (text, shapes, modules, words)
}

impl Lowerer<'_> {
    pub(crate) fn declare_shapes(&mut self, file: &File) -> Result<(), LowerError> {
        let (text, shapes, modules, words) = project(file);
        let mut ids = vec![0; file.shapes.len()+file.enums.len()];
        let n = cl_ffi::cl_declare_shapes(&text, &shapes, &modules, &words,
            u32::try_from(file.enums.len()).unwrap(), &mut ids).unwrap();
        for &id in &ids[..n as usize] {
            let i = id as usize;
            let ty = if let Some(shape) = file.shapes.get(i) {
                Ty::Record(shape.name.clone())
            } else {
                Ty::TaggedEnum(file.enums[i-file.shapes.len()].name.clone())
            };
            self.ty_id(&ty)?;
        }
        Ok(())
    }
}
