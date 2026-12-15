#[allow(dead_code)]
mod k { include!(env!("K_BINDINGS")); }
#[path="readings.rs"] mod readings;

fn main() {
    let names:Vec<_>=include_str!("readings.txt").lines().filter(|s|!s.starts_with('#'))
        .filter_map(|s|s.split_whitespace().next()).collect();
    let mut state=0x9320_a6d2_771f_5921u64;
    let mut counts=[[0usize;2];3];
    let mut dst=[0u8;1400];
    for i in 0..1_000_000 {
        state=state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut cell=names[(state>>32) as usize%names.len()].as_bytes().to_vec();
        let bits=state.rotate_left(19);
        let ms=match i%13 {
            0=>-0.,1=>f64::INFINITY,2=>f64::NAN,3=>f64::MAX,4=>0.0625,
            5=>f64::from_bits(bits),_=>((bits>>32) as i32 as f64)/1000.
        };
        match i%10 {
            0=>cell.clear(),
            1=>cell.extend_from_slice(&bits.to_le_bytes()),
            2=>cell=vec![(i/10) as u8;1+(state%65) as usize],
            3=>cell.extend_from_slice("é\n⛵\t\0中".as_bytes()),
            4=>cell.truncate((bits as usize)%(cell.len()+1)),
            5=>cell=(0..(state%50)).map(|j|bits.rotate_right(j as u32) as u8).collect(),
            _=>()
        }
        let pat=match i%4 {0=>&cell[..cell.len()/2],1=>b",",2=>b"" as &[u8],_=>&cell[cell.len()/2..]};
        let text=std::str::from_utf8(&cell);
        assert_eq!(k::gd_utf8(&cell).unwrap(),text.is_ok(),"utf8 {i} {cell:?}");
        counts[0][usize::from(text.is_err())]+=1;
        let found=text.ok().zip(std::str::from_utf8(pat).ok()).and_then(|(s,p)|s.find(p)).map_or(u32::MAX,|p|p as u32);
        assert_eq!(k::gd_find(&cell,pat).unwrap(),found,"find {i} {cell:?} {pat:?}");
        counts[1][usize::from(found==u32::MAX)]+=1;
        let header=i%97==0;
        let line=if header {Some(readings::header().to_owned())} else {text.ok().map(|s|readings::beside(s,ms))};
        let room=match i%5 {0=>0,1=>line.as_ref().map_or(1,String::len),2=>line.as_ref().map_or(0,|s|s.len().saturating_sub(1)),_=>dst.len()};
        dst.fill(0xa5);
        let n=k::game_space_readout(&cell,ms,header,&mut dst[..room]).unwrap();
        let size=line.as_ref().map_or(u32::MAX,|s|s.len() as u32);
        let expected=line.as_deref().filter(|s|s.len()<=room).unwrap_or("").as_bytes();
        assert!(n==size && dst.starts_with(expected) && dst[expected.len()..].iter().all(|&b|b==0xa5),
            "readout {i} name {cell:?} ms {:016x} header {header} room {room} Rust {line:?} K {n} {:?}",ms.to_bits(),&dst[..room]);
        counts[2][usize::from(line.is_none())]+=1;
    }
    for (name,[ok,other]) in ["utf8","find","readout"].into_iter().zip(counts) {
        assert!(ok>0 && other>0);
        println!("{name} {} inputs, {ok} successes, {other} invalid or absent",ok+other);
    }
}
