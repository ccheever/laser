#![allow(dead_code)]
struct Links { style_column: Option<u32>, routes: Option<u32>, mask: u32 }
struct Host { column: u32 }
mod exact_core_plan {
    pub mod vocab {
        pub fn column_index(column: u32) -> u32 { column + 1 }
    }
}
mod routing {
    pub fn checked(route: u32) -> u32 { route + 1 }
}

fn select<const ROUTES: bool>(custom: bool, linked: bool) {
    let host = Host { column: 8 };
    let links = Links { style_column: custom.then_some(3), routes: linked.then_some(18), mask: 41 };
    // SELECT
    assert_eq!(column, 9);
    assert_eq!(links.mask, 41);
    println!("[{},{},{},{},{}]", ROUTES as u8, custom as u8, linked as u8,
        links.style_column.unwrap(), links.routes.unwrap_or_default());
}

fn main() {
    for custom in [false, true] {
        for linked in [false, true] {
            select::<false>(custom, linked);
            select::<true>(custom, linked);
        }
    }
    for canonical in ["", "/", "/foo?y=3", "/β/😄", "/a\0b"] {
        let detail = /* PROJECTION */;
        println!("[{:?},{:?}]", canonical.as_bytes(), detail.as_bytes());
    }
}
