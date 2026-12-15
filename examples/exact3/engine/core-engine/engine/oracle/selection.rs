#![allow(dead_code)]
// COLUMN
struct Links { style_column: Option<Column>, routes: Option<u32>, mask: u32 }
struct Host { column: Column }
mod exact_core_plan {
    pub mod vocab {
        use super::super::Column;
        // INDEX
    }
}
mod routing {
    pub fn checked(route: u32) -> u32 { route + 1 }
}

fn select<const ROUTES: bool>(host: Host, custom: Option<Column>, linked: bool) {
    let links = Links { style_column: custom, routes: linked.then_some(18), mask: 41 };
    // SELECT
    assert_eq!(links.mask, 41);
    println!("[{},{},{},{},{},{},{}]", ROUTES as u8, host.column as u8,
        custom.map_or(6, |c| c as u8), linked as u8, links.style_column.unwrap() as u8,
        links.routes.unwrap_or_default(), column);
}

fn main() {
    use Column::*;
    let columns = [Web, Ios, Mac, Neutral, Material, Terminal];
    for column in columns {
        for custom in [None].into_iter().chain(columns.map(Some)) {
            for linked in [false, true] {
                select::<false>(Host { column }, custom, linked);
                select::<true>(Host { column }, custom, linked);
            }
        }
    }
    for canonical in ["", "/", "/foo?y=3", "/β/😄", "/a\0b"] {
        let detail = /* PROJECTION */;
        println!("[{:?},{:?}]", canonical.as_bytes(), detail.as_bytes());
    }
}
