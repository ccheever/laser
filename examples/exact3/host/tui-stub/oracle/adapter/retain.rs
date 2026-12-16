// Fixed-width descriptors and opaque backing storage lent to K.
struct DiagnosticLoan {
    fields: [u32; 7],
    text: Vec<u8>,
}

impl DiagnosticLoan {
    fn new(
        mask: u32,
        line: u32,
        column: u32,
        file: &str,
        id: &str,
        message: &str,
        fix: &str,
    ) -> Self {
        let mut fields = [0; 7];
        let mut text = vec![0; file.len() + id.len() + message.len() + fix.len()];
        assert!(
            ffi::tui_retain(
                mask,
                line,
                column,
                file.as_bytes(),
                id.as_bytes(),
                message.as_bytes(),
                fix.as_bytes(),
                &mut text,
                &mut fields
            )
            .unwrap()
        );
        Self { fields, text }
    }

    fn view(&self) -> ReloadDiagnostic {
        let [mask, line, column, file, id, message, fix] = self.fields;
        let text = |start: u32, end: u32| {
            std::str::from_utf8(&self.text[start as usize..end as usize])
                .unwrap()
                .to_owned()
        };
        ReloadDiagnostic {
            file: (mask & 1 != 0).then(|| text(0, file)),
            line: (mask & 2 != 0).then_some(line),
            column: (mask & 4 != 0).then_some(column),
            id: text(file, id),
            message: text(id, message),
            fix: (mask & 8 != 0).then(|| text(message, fix)),
        }
    }
}

impl From<&ReloadDiagnostic> for DiagnosticLoan {
    fn from(d: &ReloadDiagnostic) -> Self {
        let mask = u32::from(d.file.is_some())
            | (u32::from(d.line.is_some()) << 1)
            | (u32::from(d.column.is_some()) << 2)
            | (u32::from(d.fix.is_some()) << 3);
        Self::new(
            mask,
            d.line.unwrap_or_default(),
            d.column.unwrap_or_default(),
            d.file.as_deref().unwrap_or_default(),
            &d.id,
            &d.message,
            d.fix.as_deref().unwrap_or_default(),
        )
    }
}

impl ReloadDiagnostic {
    pub fn simple(id: impl Into<String>, message: impl Into<String>) -> Self {
        DiagnosticLoan::new(16, 0, 0, "", &id.into(), &message.into(), "").view()
    }
}

fn build_diags_array(vm: &mut Vm, diags: &[ReloadDiagnostic]) -> Result<JsValue, JsValue> {
    build_array(vm, diags, 9, 10, build_diag_obj)
}

fn build_array<T>(
    vm: &mut Vm,
    items: &[T],
    alloc_error: u32,
    push_error: u32,
    convert: impl Fn(&mut Vm, &T) -> Result<JsValue, JsValue>,
) -> Result<JsValue, JsValue> {
    let count = u32::try_from(items.len()).unwrap();
    let (mut last, mut done, mut root) = (0, 0, 0);
    let mut item = Ok(JsValue::UNDEFINED);
    loop {
        last = ffi::tui_diags(last, done, count, item.is_ok()).unwrap();
        match last {
            0 => return item,
            1 => match alloc_array(vm, items.len(), ElementsKind::PackedValues) {
                Ok(arr) => root = vm.push_root(JsValue::from_object(arr)),
                Err(_) => item = Err(make_err(vm, &vm_text(alloc_error, ""))),
            },
            2 => item = convert(vm, &items[done as usize]),
            3 => {
                let ptr = vm.root_at(root).as_ptr().unwrap();
                item = array_push(vm, ptr, item?)
                    .map(|_| JsValue::UNDEFINED)
                    .map_err(|_| make_err(vm, &vm_text(push_error, "")));
                done += 1;
            }
            4 => {
                let out = vm.root_at(root);
                vm.pop_roots(root);
                return Ok(out);
            }
            _ => unreachable!(),
        }
    }
}
