use exact_game_data::encode;
use exact_game_store::{paged_text, PagedDifference, PagedVec};
fn text(keyed: bool, present: bool, s: &str) {
    let mut bytes = [0u8; 16];
    bytes[..s.len()].copy_from_slice(s.as_bytes());
    print!("pagetext,{},{},{}", keyed as u32, present as u32, s.len());
    for v in bytes.chunks_exact(4) {
        print!(",{}", u32::from_le_bytes(v.try_into().unwrap()));
    }
    println!();
}
pub fn observe() {
    byte_slots();
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    sequence::<()>();
    std::panic::set_hook(hook);
    sequence::<u8>();
    sequence::<u32>();
    sequence::<u64>();
    sequence::<[u32; 2]>();
    for n in [0, 1, 2, 63, 64, 65, 511, 512, 513, 600, 1024, 1025] {
        let a: PagedVec<u32> = (0..n).collect();
        for op in 0..4 {
            if n == 0 && op == 2 {
                continue;
            }
            let mut b = a.clone();
            match op {
                1 => b = (0..n).collect(),
                2 => *b.get_mut(n - 1).unwrap() = u32::MAX,
                3 => {
                    b.push(n);
                }
                _ => {}
            }
            a.work().reset();
            let mut list = Vec::new();
            a.differing_rows(&b, |i| list.push(i));
            let probes = a.work().counters().row_marks_probed();
            let first = a.first_difference(&b).unwrap_or(u32::MAX);
            assert_eq!(list.first().copied().unwrap_or(u32::MAX), first);
            assert_eq!(a.first_difference(&b), b.first_difference(&a));
            let path = PagedDifference::vector(&a, &b, vec![12, 1]);
            assert_eq!(
                path.as_ref().map(|v| v.field.clone()),
                list.first().map(|&i| vec![12, 1, i])
            );
            println!("pagewalk,{n},{op},{probes},{first},{}", list.len());
        }
    }
    for x in [
        0,
        0x8000_0000,
        0x7f80_0000,
        0x7fc0_1000,
        0xff80_0001,
        1,
        0xffff_ffff,
    ] {
        for y in [0, 0x8000_0000, 0x7fc0_0000, 0xff80_0001, 1, 0xffff_ffff] {
            let (x, y) = (f32::from_bits(x), f32::from_bits(y));
            let a: PagedVec<f32> = [x].into_iter().collect();
            let b: PagedVec<f32> = [y].into_iter().collect();
            let bits = |v: f32| u32::from_le_bytes(encode(&v).try_into().unwrap());
            println!(
                "pagebytes,{},{},{}",
                bits(x),
                bits(y),
                u32::from(a.first_difference(&b).is_some())
            );
        }
    }
    let d = PagedDifference::keyed(vec![7], (&42u32, Some(&7u32)), (&42u32, None));
    text(true, true, &d.a);
    text(true, false, &d.b);
    text(false, true, &paged_text(Some(&7u32)));
    text(false, false, &paged_text::<u32>(None));
}

fn byte_slots() {
    // The original PagedVec stores 512 initialized u32 values per leaf.
    let mut page = PagedVec::<u32>::new();
    for i in 0u32..512 {
        let value = i.wrapping_mul(0x9e37_79b9);
        page.push(value);
        println!("slotdata,1,{i},{value},1,{}", page.get(i).unwrap());
    }
    for i in [0, 7, 8, 31, 63, 64, 65, 255, 256, 510, 511] {
        page.erase(i);
        let value = page.get(i);
        println!("slotdata,2,{i},0,{},{}", value.is_some() as u32, value.copied().unwrap_or(0));
    }
    for i in [1u32, 32, 62, 254, 509] {
        let value = u32::MAX - i;
        *page.get_mut(i).unwrap() = value;
        println!("slotdata,1,{i},{value},1,{}", page.get(i).unwrap());
    }
    for i in 0..512 {
        let value = page.get(i);
        println!("slotdata,0,{i},0,{},{}", value.is_some() as u32, value.copied().unwrap_or(0));
    }
}

fn sequence<T: exact_game_data::Data + Copy + 'static>() {
    use exact_game_data::{Data, Shape};
    let mut output = [0u8; 128];
    let minimum = T::shape().least();
    let (cap, size) = match std::panic::catch_unwind(PagedVec::<T>::shape) {
        Ok(Shape::Seq(item, cap)) => {
            assert_eq!(item.least(), minimum);
            (cap.0, 0)
        }
        Ok(_) => panic!("expected a sequence"),
        Err(payload) => {
            let text = payload.downcast_ref::<&'static str>().unwrap();
            output[..text.len()].copy_from_slice(text.as_bytes());
            (0, text.len())
        }
    };
    print!("pageseq,{},{},{cap},{size}", minimum as u32, minimum >> 32);
    for v in output.chunks_exact(4) {
        print!(",{}", u32::from_le_bytes(v.try_into().unwrap()));
    }
    println!();
}
