impl Codec {
    fn rust_type(&self) -> String {
        ks_codec_output(0, self.ks_kind(), "").unwrap()
    }

    fn decode_expr(&self, style_id: &str, _admits_auto: bool) -> String {
        ks_codec_output(1, self.ks_kind(), style_id).unwrap()
    }

    fn encode_stmt(&self, access: &str) -> String {
        ks_codec_output(2, self.ks_kind(), access).unwrap()
    }

    fn is_copy(&self) -> bool {
        let (kind, detail) = self.ks_kind();
        laser_style::ks_codec_emit(3, kind, detail.as_bytes(), &[], &mut []).unwrap() == 1
    }
}

fn ks_codec_output(op: u32, (kind, detail): (u32, &str), arg: &str) -> Option<String> {
    let mut dst = vec![0; 128];
    loop {
        let n = laser_style::ks_codec_emit(op, kind, detail.as_bytes(), arg.as_bytes(), &mut dst)
            .unwrap();
        match n {
            -1 => return None,
            n if n < 0 => dst.resize((-2 - n) as usize, 0),
            n => {
                dst.truncate(n as usize);
                return Some(String::from_utf8(dst).unwrap());
            }
        }
    }
}

fn emit_grid_seam(w: &mut String, id: &str, seam: GridSeam) -> bool {
    let op = match seam {
        GridSeam::Decode => 4,
        GridSeam::Dynamic => 5,
    };
    let Some(line) = ks_codec_output(op, (0, ""), id) else {
        return false;
    };
    w.push_str(&line);
    true
}

fn at(row: &StyleRow) -> String {
    ks_codec_output(6, (u32::from(row.rare), ""), &row.field).unwrap()
}

fn ks_row_code(w: &mut String, schema: &Schema, mode: u32) {
    let rows = ks_schema_rows(schema);
    let mut dst = vec![0; 512];
    loop {
        let n = laser_style::ks_emit_row_code(mode, &rows, &mut dst).unwrap();
        match n {
            -1 => panic!("invalid schema input"),
            n if n < 0 => dst.resize((-2 - n) as usize, 0),
            n => {
                w.push_str(std::str::from_utf8(&dst[..n as usize]).unwrap());
                return;
            }
        }
    }
}
fn emit_style_encoding(w: &mut String, schema: &Schema) {
    ks_row_code(w, schema, 0)
}
fn emit_rare_copy(w: &mut String, schema: &Schema) {
    ks_row_code(w, schema, 1)
}
fn emit_cold_copy(w: &mut String, schema: &Schema) {
    ks_row_code(w, schema, 2)
}
fn emit_inherited_colors(w: &mut String, schema: &Schema) {
    ks_row_code(w, schema, 3)
}
