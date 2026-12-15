use super::*;
use crate::locales_projection::row;
use exact_plan::Stdlib;
fn keys<'a>(items: impl Iterator<Item = &'a String>) -> Vec<u8> {
    let mut data = vec![];
    for s in items {
        row(&mut data, s, 0, &[]);
    }
    data
}
fn names(strings: Option<&contract_types::strings::Strings>) -> (Vec<u8>, Vec<u32>) {
    let mut data = vec![];
    let mut ends = vec![];
    for s in strings.into_iter().flat_map(|x| x.tables.keys()) {
        data.extend(s.as_bytes());
        ends.push(data.len().try_into().unwrap());
    }
    (data, ends)
}
impl Lowerer<'_> {
    fn allocate_locale(&mut self, name: &str) -> Result<exact_plan::SlotsId, LowerError> {
        let ty = self.ty_id(&Ty::String)?;
        let base = &self.types.shapes.strings.as_deref().unwrap().base;
        let init = self.b.constant(&Value::str(base));
        Ok(self.b.slot(name, ty, init))
    }
    fn format_state(&self) -> u32 {
        match self.format {
            None => 0,
            Some(None) => 1,
            Some(Some(_)) => 2,
        }
    }
    pub(crate) fn text_call(
        &mut self,
        asm: &mut Asm,
        args: &[Expr],
        span: Span,
        scope: &Scope,
        locals: &mut u16,
    ) -> Result<Ty, LowerError> {
        let key = match args.first() {
            Some(Expr::Str(s, _)) => Some(s),
            _ => None,
        };
        let argc = args.len().try_into().unwrap();
        let mut cursor = 0u64;
        let mut string = false;
        loop {
            let i = (cursor >> 32) as usize;
            let named = matches!(args.get(i + 1), Some(Expr::NamedArg(..)));
            let sites = self.sites.as_mut().and_then(|s| s.translations.as_mut());
            cursor = cl_ffi::cl_strings_text_call(
                cursor,
                self.types.shapes.strings.is_some(),
                key.is_some(),
                self.locale.is_some(),
                argc,
                named,
                string,
                sites.is_some(),
            )
            .unwrap();
            let index = (cursor >> 32) as usize;
            match cursor as u32 {
                1 => self.locale = Some(self.allocate_locale(CL_LOCALES_SLOT)?),
                2 => {
                    self.texts_used.insert(key.unwrap().clone());
                }
                3 => {
                    asm.load_slot(self.locale.unwrap());
                }
                4 => {
                    asm.str(self.b.str(key.unwrap()));
                }
                5 => {
                    let Expr::NamedArg(name, ..) = &args[index] else {
                        unreachable!()
                    };
                    asm.str(self.b.str(name));
                }
                6 => {
                    let Expr::NamedArg(_, value, _) = &args[index] else {
                        unreachable!()
                    };
                    string = crate::expr::compile(self, asm, value, scope, locals)?.is_string();
                }
                7 => {
                    asm.call(Stdlib::ToString);
                }
                8 => {
                    asm.list(crate::expr::members(index, span)?);
                }
                9 => {
                    asm.call(Stdlib::T);
                }
                10 => {
                    sites.unwrap().insert(span);
                }
                11 => return Ok(Ty::String),
                12 => return err(CL_LOCALES_STRINGS_ID, CL_LOCALES_KEY_ERROR, span),
                13 => {
                    return err(
                        CL_LOCALES_STRINGS_ID,
                        CL_LOCALES_NAMED_ERROR,
                        args[index].span(),
                    );
                }
                14 => {
                    crate::expr::members(2 * (args.len() - 1), span)?;
                    unreachable!()
                }
                _ => unreachable!(),
            }
        }
    }
    pub(crate) fn push_format_locale(&mut self, asm: &mut Asm) -> Result<(), LowerError> {
        // A cached load does not need a table loan.
        let (data, ends) = names(
            self.types
                .shapes
                .strings
                .as_deref()
                .filter(|_| self.format.is_none()),
        );
        let mut result = vec![
            0;
            crate::locales_projection::format_capacity(ends.len())
                .expect("format batch exceeds ABI byte count")
        ];
        let mut offsets = vec![0; ends.len()];
        let op = cl_ffi::cl_strings_push_format_locale(
            self.format_state(),
            &data,
            &ends,
            &mut result,
            &mut offsets,
        )
        .unwrap();
        match op {
            3 => self.format = Some(None),
            4 => {
                self.format = Some(None);
                self.format = Some(Some(self.allocate_locale(CL_LOCALES_FORMAT_SLOT)?));
            }
            1 | 2 => {}
            _ => unreachable!(),
        }
        match op {
            1 | 3 => {
                asm.str(self.b.str(""));
            }
            2 | 4 => {
                asm.load_slot(self.format.flatten().unwrap());
            }
            _ => unreachable!(),
        }
        Ok(())
    }
    pub(super) fn bake_texts(&mut self) -> Result<(), LowerError> {
        let strings = self.types.shapes.strings.as_deref();
        let base = strings.map_or("", |s| s.base.as_str());
        let (data, ends) = names(strings);
        let mut order = vec![0; ends.len() * 2];
        let plan = self.b.plan();
        let mut resources = vec![];
        for r in &plan.resources {
            let kind = 3 + plan.field_index(r.ty, CL_LOCALES_FIELD).is_some() as u8;
            row(&mut resources, plan.str(r.source), kind, &[]);
        }
        let flags = cl_ffi::cl_declare_strings(
            strings.is_some(),
            base.as_bytes(),
            &data,
            &ends,
            self.locale.is_some(),
            self.format_state(),
            self.sets_locale,
            &resources,
            &mut order,
        )
        .unwrap();
        assert_ne!(flags, u32::MAX);
        if flags == 0 {
            return Ok(());
        }
        if flags & 1 != 0 {
            self.locale = Some(self.allocate_locale(CL_LOCALES_SLOT)?);
        }
        let tables: Vec<_> = strings.unwrap().tables.iter().collect();
        let formats = (flags & 4 != 0)
            .then(|| {
                crate::formats::records(
                    order
                        .chunks_exact(2)
                        .map(|p| tables[p[0] as usize].0.as_str()),
                )
            })
            .flatten();
        let used = keys(self.texts_used.iter());
        for (i, pair) in order.chunks_exact(2).enumerate() {
            let (locale, table) = tables[pair[0] as usize];
            let entries: Vec<_> = table.iter().collect();
            let mut selected = vec![0; entries.len()];
            let n = cl_ffi::cl_strings_texts(&used, &keys(table.keys()), &mut selected).unwrap();
            let texts: Vec<_> = selected[..n as usize]
                .iter()
                .map(|&j| {
                    let (k, v) = entries[j as usize];
                    (k.as_str(), v.as_str())
                })
                .collect();
            self.b.locale(
                locale,
                pair[1] != 0,
                formats.as_ref().map_or("", |r| r[i].as_str()),
                &texts,
            );
        }
        if flags & 2 != 0 {
            self.b.set_locale(self.locale.unwrap());
        }
        if flags & 4 != 0 {
            self.b.set_format(self.format.flatten().unwrap());
        }
        Ok(())
    }
}
