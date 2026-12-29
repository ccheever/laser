#[repr(C)]
#[derive(Clone, Copy)]
pub struct Range {
    pub from: u32,
    pub to: u32,
}

pub fn split(text: &[u8]) -> Vec<Range> {
    let mut fields = Vec::new();
    let mut from = 0;
    for (i, &b) in text.iter().enumerate() {
        if b == b',' || b == b'\n' {
            fields.push(Range { from: from as u32, to: i as u32 });
            from = i + 1;
        }
    }
    if from < text.len() {
        fields.push(Range { from: from as u32, to: text.len() as u32 });
    }
    fields
}
