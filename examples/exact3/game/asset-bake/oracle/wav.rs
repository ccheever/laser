use crate::{encode::wav, hex};
use exact_game_asset_bake::wav::Sound;

fn decode(data: &[u8]) -> Result<Sound, String> {
    let result = exact_game_asset_bake::wav::decode(data);
    match &result {
        Ok(sound) => {
            for (packed,writer) in [(false,exact_game_asset::record::write_sound as fn(u32,u8,&[i16])->Vec<u8>),
                (true,exact_game_asset::record::write_packed_sound)]{
                println!("makepcm {packed} {} {}",hex(data),hex(&writer(sound.rate,sound.channels,&sound.samples)));
            }
            let pcm: Vec<_> = sound.samples.iter().flat_map(|s| s.to_le_bytes()).collect();
            println!("wav {} {} {} {}", sound.rate, sound.channels, hex(data), hex(&pcm));
        }
        Err(msg) => {
            println!("wav 0 0 {} {}", hex(data), hex(msg.as_bytes()));
            let e=exact_game_asset_bake::facts::wav_facts(data).err().unwrap();
            println!("facterror 4 0 {} {} {}",hex(msg.as_bytes()),hex(e.message.as_bytes()),hex(e.fix.as_bytes()));
        }
    }
    result
}

pub fn harvest() {
    every_format_decodes_to_sixteen_bits();
    every_hostile_file_is_refused_with_a_sentence();
    let base = wav(1, 1, 1, 8, &[1, 2]);
    for n in [0, 11, 12, 19, 20, 35, 36, 51, 52, 59, 60, 61, 62] {
        let _ = decode(&base[..n]);
    }
    for tag in [0, 1, 3, 65534, 65535] {
        let _ = decode(&wav(tag, 1, 44100, 32, &[0; 4]));
    }
    for n in [0, 15, 16, 25, 26, 27] {
        let mut f = wav(65534, 1, 1, 8, &[0]);
        f.splice(36..36, [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0]);
        f[16..20].copy_from_slice(&u32::to_le_bytes(n));
        f.drain(20+n.next_multiple_of(2) as usize..48);
        let _ = decode(&f);
    }
    for id in [*b"foob", [0xc3, 0xa9, 0xff, 0xe0], [0, 1, 2, 3]] {
        let mut f = base.clone();
        f[52..56].copy_from_slice(&id);
        f[56..60].copy_from_slice(&3u32.to_le_bytes());
        let _ = decode(&f);
    }
    for i in [0, 8, 20, 22, 24, 32, 34, 36] {
        let mut f = base.clone();
        f[i] ^= 1;
        let _ = decode(&f);
    }
    let mut f = base.clone();
    f.splice(12..12, *b"skip\x01\0\0\0x\0");
    f.extend_from_slice(b"data\x01\0\0\0a");
    let _ = decode(&f);
    let numbers = [0x7fc00000u32, 0xff800000, 0x7f800000, 0x3f800000, 1, 0x80000001];
    let _ = decode(&wav(3, 1, 1, 32, &numbers.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()));
}
