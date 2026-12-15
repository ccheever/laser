use exact_game_core::{data::Writer, Owner};

fn main() {
    for channel in ["hud", "", "a\0b", "é日"] {
        for ordinal in [u32::MAX, 0, 0x0102_0304] {
            let mut writer=Writer::new();
            writer.str(channel);
            writer.u32(ordinal);
            let bytes=writer.as_bytes();
            let key=Owner::Instance { scope: (0,0), key: bytes.into() };
            assert_eq!(key.ordered_ordinal(channel), Some(ordinal));
            println!("{:?}|{}|{:?}", channel.as_bytes(), ordinal, bytes);
        }
    }
}
