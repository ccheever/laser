fn continues(b: u8) -> bool {
    b & 0xc0 == 0x80
}

pub fn utf8(text: &[u8]) -> bool {
    let mut i = 0;
    while i < text.len() {
        let b = text[i];
        let left = text.len() - i;
        if b < 0x80 {
            i += 1;
        } else if b < 0xc2 {
            return false;
        } else if b < 0xe0 {
            if left < 2 || !continues(text[i + 1]) {
                return false;
            }
            i += 2;
        } else if b < 0xf0 {
            if left < 3 || !continues(text[i + 1]) || !continues(text[i + 2]) {
                return false;
            }
            if b == 0xe0 && text[i + 1] < 0xa0 {
                return false;
            }
            if b == 0xed && text[i + 1] > 0x9f {
                return false;
            }
            i += 3;
        } else if b < 0xf5 {
            if left < 4 || !continues(text[i + 1]) || !continues(text[i + 2]) || !continues(text[i + 3]) {
                return false;
            }
            if b == 0xf0 && text[i + 1] < 0x90 {
                return false;
            }
            if b == 0xf4 && text[i + 1] > 0x8f {
                return false;
            }
            i += 4;
        } else {
            return false;
        }
    }
    true
}
