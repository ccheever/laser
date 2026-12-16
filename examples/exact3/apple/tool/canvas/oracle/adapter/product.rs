fn canvas_bytes(mut write: impl FnMut(&mut [u8]) -> std::result::Result<i64, crate::ffi::LaserError>) -> String {
    let mut dst = vec![0; 256];
    loop {
        let n = write(&mut dst).expect("Canvas writer");
        if n < 0 {
            dst.resize((-n) as usize, 0);
        } else {
            dst.truncate(n as usize);
            return String::from_utf8(dst).unwrap();
        }
    }
}

fn arguments(data: String) -> Vec<String> {
    data.split_terminator('\0').map(String::from).collect()
}

impl CanvasProduct {
    fn canvas_bits(&self) -> u32 {
        [self.images, self.field_events, self.secure_field, self.field_change,
         self.field_submit, self.field_keys, self.hover, self.accessibility_hidden,
         self.status_announcements, self.authored_inert, self.prompt_fields, self.clock]
            .iter().enumerate().map(|(i,&b)| (b as u32)<<i).sum()
    }

    pub(super) fn emit_clock(&self, header: &mut String, swift: &mut String) {
        let bits = self.canvas_bits();
        header.push_str(&canvas_bytes(|dst|crate::ffi::at_canvas_clock(bits,false,dst)));
        swift.push_str(&canvas_bytes(|dst|crate::ffi::at_canvas_clock(bits,true,dst)));
    }

    pub(super) fn swift_input_flags(&self) -> impl Iterator<Item=String> {
        arguments(canvas_bytes(|dst|crate::ffi::at_canvas_inputs(self.canvas_bits(),dst))).into_iter()
    }

    pub(super) fn resident_swift_defines(&self, kind: ResidentKind) -> Vec<String> {
        let mut args: Vec<_> = prebuilt::Recipe::new(kind).swift_defines().collect();
        args.extend(arguments(canvas_bytes(|dst|crate::ffi::at_canvas_defines(self.canvas_bits(),dst))));
        args
    }
}
