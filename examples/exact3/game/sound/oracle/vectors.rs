use exact_game_audio::Audio;
use exact_game_session::Session;
use exact_game_sound::Sound;
fn main(){
 let mut owner=Session::new(0,0);
 let bank=Audio::new();
 let mut s=Sound::new(&bank,owner.reader());
 s.sounds();
 let bytes=bank.encode().iter().map(|b|format!("\\x{b:02x}")).collect::<String>();
 println!("@export_abi\npub fn test_bank() -> bool:\n\tvar buf: FixedArray[u8, {}]=fixed_new()\n\tif snd_copy(src: b\"{bytes}\", edit dst: buf.as_mut_slice())!={}: return false",s.output.len(),s.output.len());
 for (i,b) in s.output.iter().enumerate(){println!("\tif buf[{i}]!={b}: return false")}
 println!("\treturn true");
}
