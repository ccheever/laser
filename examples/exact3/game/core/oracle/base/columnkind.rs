#![allow(dead_code, unused_imports)]
use exact_game_core::{Class, ColumnEntry};
use std::mem::{align_of, needs_drop, size_of};
mod fighter {
    include!("fighter_kind.rs");
    pub fn exercise() {
        let c=list().columns;
        super::exercise::<Fighter>(&c[0], false);
        super::exercise::<Pack>(&c[1], true);
    }
}
mod cache {
    include!("cache_kind.rs");
    pub fn exercise() { super::exercise::<Cache>(&list().columns[0], false); }
}
mod owning {
    include!("owning_kind.rs");
    pub fn exercise() {
        let c=list().columns;
        super::exercise::<Anchor>(&c[0], false);
        super::exercise::<Loose>(&c[1], true);
        super::exercise::<Fragile>(&c[2], true);
    }
}
mod dense {
    include!("dense_kind.rs");
    pub fn exercise() {
        let c=list().columns;
        super::exercise::<Count>(&c[0], false);
        super::exercise::<Heat>(&c[1], false);
        super::exercise::<Step>(&c[2], false);
        super::exercise::<Spin>(&c[3], false);
    }
}
fn exercise<T>(c: &ColumnEntry, owned: bool) {
    let derived = matches!(c.class, Class::Derived);
    let stride = size_of::<T>();
    let align = align_of::<T>();
    let drops = needs_drop::<T>();
    let body = 1 + 2 * u64::from(derived) + u64::from(owned);
    let handle = if derived { u32::MAX } else { 41 };
    for rows in [64,512] {
        let k = (c.kind)(rows);
        assert_eq!(k.name(),c.name);
        let codec = k.shape().is_some();
        let data = std::alloc::Layout::array::<T>(rows).unwrap();
        let (page,offset) = std::alloc::Layout::new::<[u64;8]>().extend(data).unwrap();
        for word in [c.id,body,stride as u64,align as u64,u64::from(drops),u64::from(handle),rows as u64] {
            eprintln!("{word}");
        }
        for word in [k.id(),u64::from(matches!(k.class(), Class::Derived)),rows as u64,
                     stride as u64,page.align() as u64,offset as u64,page.size() as u64,
                     u64::from(owned),u64::from(drops),u64::from(codec),k.page_bytes(),
                     if codec {41} else {u64::from(u32::MAX)}] {
            println!("{word}");
        }
    }
}
fn main() {
    fighter::exercise();
    cache::exercise();
    owning::exercise();
    dense::exercise();
}
