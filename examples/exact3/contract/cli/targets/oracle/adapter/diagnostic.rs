    pub fn to_json(&self) -> Value {
        self.file.to_str().expect("manifest display path must be UTF-8");
        let bytes = crate::targets_binding::write(&transport::diagnostic(self),cli_k::cli_preflight_diagnostic_to_json);
        let mut fields = crate::targets_binding::Fields(&bytes);
        let mut object = serde_json::Map::new();
        while !fields.0.is_empty() {
            object.insert(fields.read(), Value::String(fields.read()));
        }
        Value::Object(object)
    }

    pub(crate) fn compile_error(self) -> CompileError {
        let bytes = crate::targets_binding::write(&transport::diagnostic(&self),cli_k::cli_preflight_compile_error);
        let end = bytes.len() - 28;
        let mut fields = crate::targets_binding::Fields(&bytes[end..]);
        let phase = crate::targets_binding::Fields(&bytes[fields.word()..]).read();
        let id = crate::targets_binding::Fields(&bytes[fields.word()..]).read();
        let message = crate::targets_binding::Fields(&bytes[fields.word()..]).read();
        assert_eq!((fields.word(),fields.word(),fields.word(),fields.word()),(0,0,0,1));
        CompileError {
            pass: match phase.as_str() { "app" => "app", _ => unreachable!() },
            id,
            message,
            file: Some(self.file.into_boxed_path()),
            span: Default::default(),
            related: Box::new([]),
        }
    }
