use exact_game_os_text::decode::*;
use exact_gpu_painter::{GlyphBitmap,GlyphFormat};
fn main(){
 let mut data=Vec::new();
 let mut count=0;
 let mut record=|raw:&[u8]|{
    let n=decode_rasterized_glyph(raw).map_or(0,|v| v.pixels.len());
    data.extend((raw.len() as u32).to_le_bytes());
    data.extend((n as u32).to_le_bytes());
    data.extend(raw);
    count+=1;
 };
 let bytes=encode_rasterized_glyph(&GlyphBitmap{width:4,height:4,bearing_x:-1,bearing_y:4,format:GlyphFormat::Alpha8,pixels:vec![128;16]});
 for i in 0..=bytes.len(){record(&bytes[..i])}
 for (i,b) in [(3,90),(4,255),(8,0),(16,2),(16,1)]{let mut v=bytes.clone(); v[i]=b;record(&v);}
 record(&[bytes.as_slice(),&[0]].concat());
 println!("got_bitmap {count} {}",data.iter().map(|b|format!("{b:02x}")).collect::<String>());
}
