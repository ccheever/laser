// Render each retained appearance pair in an actual bound session.
use exact_kernel_style::{style::roles, Color, ColorValue};

fn render(ids: &[u8]) {
    let pair = ColorValue::LightDark(Color(0x1f2a22ff), Color(0xece7daff));
    let roles = roles::Roles::new(ids.iter().map(|&id| (id, pair)).collect());
    let _guard = roles::bind(&roles);
    print!("{:02x}", ids.len());
    for &id in ids {
        print!("{id:02x}");
    }
    for byte in roles::theme_css().as_bytes() {
        print!("{byte:02x}");
    }
    println!();
}

fn main() {
    render(&[]);
    for id in 0..=u8::MAX {
        if roles::role_of(id).is_none() {
            break;
        }
        render(&[id]);
    }
    render(&[6, 4]);
    render(&[5, 1, 30, 0, 6, 4]);
    render(&[17, 255, 30, 17]);
}
