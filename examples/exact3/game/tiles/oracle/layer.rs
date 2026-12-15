use exact_game_tiles::*;
const WALL: Cell = Cell {
    tile: 1,
    flags: SOLID,
};
fn packed(c: Cell) -> i32 {
    c.tile as i32 | (c.flags as i32) << 16
}
fn bytes(s: &str) -> String {
    format!(
        "b\"{}\"",
        s.bytes().map(|b| format!("\\x{b:02x}")).collect::<String>()
    )
}
pub fn vectors() {
    let source = std::fs::read_to_string("tiles/tests/common/level.txt").unwrap();
    let book = [
        ('.', Cell::EMPTY),
        ('#', WALL),
        (
            '=',
            Cell {
                tile: 2,
                flags: ONE_WAY,
            },
        ),
        (
            '🪨',
            Cell {
                tile: 65535,
                flags: 15,
            },
        ),
    ];
    let duplicate = [('#', WALL), ('#', Cell::EMPTY)];
    let bad = [('!', Cell { tile: 0, flags: 16 })];
    let cases: &[(&str, _, &[(char, Cell)])] = &[
        ("..##\n#...", [-9, -1], &book[..2]),
        ("?", [0, 0], &book),
        ("#\n##", [0, 0], &book),
        ("#", [i32::MAX, 0], &book),
        ("\n", [0, i32::MAX], &book),
        ("", [0, 0], &duplicate),
        ("", [0, 0], &bad),
        ("", [0, 0], &[('\r', WALL)]),
        ("", [0, 0], &[('\n', WALL)]),
        ("", [0, 0], &book),
        ("🪨.\r\n#=\r\n", [-2, 7], &book),
        ("#\r", [0, 0], &book),
        ("#", [i32::MAX - 1, i32::MAX - 1], &book),
        ("??\n#", [0, 0], &book),
        ("#\n??", [0, 0], &book),
        (&source, [0, 0], &book[..3]),
    ];
    for (i, &(s, origin, legend)) in cases.iter().enumerate() {
        let mut result = Layer::from_text(origin, s, legend);
        let code = match &result {
            Ok(_) => 0,
            Err(TextError::Legend) => 1,
            Err(TextError::Ragged) => 2,
            Err(TextError::Unknown) => 3,
            Err(TextError::Extent) => 4,
        };
        println!(
            "pub fn test_text_{i}() -> bool:\n\tvar book: FixedArray[u32, {}]=fixed_new()",
            legend.len() * 2
        );
        for (j, &(c, v)) in legend.iter().enumerate() {
            println!(
                "\tbook[{}]={}\n\tbook[{}]={}",
                j * 2,
                c as u32,
                j * 2 + 1,
                packed(v)
            );
        }
        let [x, y] = origin;
        let mut end = origin;
        let mut expected = String::new();
        let mut chunks = 0;
        if let Ok(ref mut layer) = result {
            end[0] += s.lines().next().unwrap_or("").chars().count() as i32;
            end[1] += s.lines().count() as i32;
            expected = layer
                .to_text(
                    Rect {
                        min: origin,
                        max: end,
                    },
                    legend,
                )
                .unwrap();
            chunks = layer.chunks();
        }
        println!("\treturn gt_replay_text(text: {},book: book.as_slice(),x: {x},y: {y},right: {},top: {},code: {code},chunks: {chunks},expected: {})",bytes(s),end[0],end[1],bytes(&expected));
    }
    let mut layer = Layer::default();
    let mut seed = 98311u32;
    println!("pub fn test_edits() -> bool:\n\tvar store: FixedArray[i32,4092]=fixed_new()\n\tvar used: u32=0");
    for i in 0..44 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let [x, y] = match i {
            0 | 1 | 2 => [-1, -1],
            3 => [i32::MIN, i32::MAX],
            4 => [32768, 0],
            5 => [-32769, 5],
            6 => [4000000, -4000000],
            _ => [(seed % 38) as i32 - 19, ((seed >> 8) % 38) as i32 - 19],
        };
        let v = match i {
            0 | 1 => WALL,
            2 => Cell::EMPTY,
            _ => Cell {
                tile: seed as u16,
                flags: (seed >> 20) as u8 & 15,
            },
        };
        layer.set([x, y], v);
        println!("\tif not gt_replay_edit(edit store:,edit used:,x: {x},y: {y},value: {},count: {},solid: {},platform: {}): return false",packed(layer.get([x,y])),layer.chunks(),layer.solid_at([x,y]),layer.platform_at([x,y]));
    }
    println!("\treturn true");
}
pub fn changes() {
    let mut a = Layer::default();
    let mut b = Layer::default();
    for p in [[-8, 0], [0, 0], [8, 0]] {
        a.set(p, WALL)
    }
    for p in [[0, 0], [8, 0], [16, 0]] {
        b.set(p, WALL)
    }
    b.set([8, 1], WALL);
    let mut keys = vec![];
    a.changes(&b, |p| keys.push(p));
    println!("pub fn test_changes() -> bool:\n\tvar a: FixedArray[i32,198]=fixed_new()\n\tvar b: FixedArray[i32,198]=fixed_new()\n\tvar keys: FixedArray[i32,12]=fixed_new()");
    for (name, l) in [("a", &a), ("b", &b)] {
        for (i, (key, cells)) in l.chunk_map().iter().enumerate() {
            println!("\t{name}[{}]= {}", i * 66, key[0]);
            for (j, &c) in cells.iter().enumerate() {
                if c != Cell::EMPTY {
                    println!("\t{name}[{}]={}", i * 66 + 2 + j, packed(c));
                }
            }
        }
    }
    println!("\tif gt_changes(a: a.as_slice(),b: b.as_slice(),edit keys: keys.as_mut_slice())!={}: return false",keys.len());
    for (i, [x, y]) in keys.iter().enumerate() {
        println!(
            "\tif keys[{}]!= {x} or keys[{}]!= {y}: return false",
            i * 2,
            i * 2 + 1
        );
    }
    for x in -2..4 {
        println!(
            "\tif gt_changed(a: a.as_slice(),b: b.as_slice(),x: {x},y: 0)!={}: return false",
            keys.contains(&[x, 0])
        );
    }
    println!("\tif gt_equal(a: a.as_slice(),b: b.as_slice(),seed: false,identity: false)!={}: return false",a==b);
    println!("\treturn gt_equal(a: a.as_slice(),b: a.as_slice(),seed: false,identity: false)");
    let r = Rect {
        min: [-1, -1],
        max: [7, 15],
    };
    let mut layer = Layer::default();
    layer.set([0, 0], WALL);
    layer.set([-1, -1], Cell { tile: 2, flags: 0 });
    println!("pub fn test_rectangle() -> bool:\n\tvar rows: FixedArray[i32,132]=fixed_new()\n\tvar band: FixedArray[u32,2]=fixed_new()\n\tvar state: FixedArray[i32,8]=fixed_new()\n\tvar charge: u64=0");
    for (i, (key, cells)) in layer.chunk_map().iter().enumerate() {
        println!(
            "\trows[{}]= {}\n\trows[{}]= {}",
            66 * i,
            key[0],
            66 * i + 1,
            key[1]
        );
        for (j, &c) in cells.iter().enumerate() {
            if c != Cell::EMPTY {
                println!("\trows[{}]={}", 66 * i + 2 + j, packed(c));
            }
        }
    }
    println!("\tstate[0]= -1\n\tstate[1]= -1\n\tstate[2]=7\n\tstate[3]=15\n\tstate[4]= -1\n\tstate[5]= -1\n\tif gt_rect(x: -1,y: -1,right: 7,top: 15)!=2: return false");
    let mut hash = 0u32;
    for ([x, y], v) in layer.rectangle(r) {
        for val in [x, y, packed(v)] {
            hash = hash.wrapping_mul(31).wrapping_add(val as u32)
        }
    }
    println!("\tvar hash: u32=0\n\tfor i in 0..<{}:\n\t\tif not gt_next(edit state: state.as_mut_slice()): return false\n\t\tlet word=gt_rectangle(rows: rows.as_slice(),state: state.as_slice(),repeat: false,edit band: band.as_mut_slice())\n\t\tcharge+=word>>32\n\t\thash=hash*%31+%as_u32(state[6])\n\t\thash=hash*%31+%as_u32(state[7])\n\t\thash=hash*%31+%as_u32(word)\n\treturn charge==6 and hash=={hash} and not gt_next(edit state: state.as_mut_slice())",r.cells().count());
}

pub fn saved() {
    let mut layer = Layer::default();
    println!("pub fn test_saved_chunks() -> bool:\n\tvar rows: FixedArray[i32,132]=fixed_new()\n\tvar buf: FixedArray[u8,200]=fixed_new()\n\tvar cache: FixedArray[u64,2]=fixed_new()");
    println!("\tif gt_digest(rows: rows.as_slice().take(0),cached: false,edit cache: cache.as_mut_slice())!={}: return false",layer.digest(false));
    for (p, tile, flags) in [
        ([-8, 16], 0x2345, 12),
        ([-1, 23], 65535, 15),
        ([17, -1], 37, 1),
    ] {
        layer.set(p, Cell { tile, flags });
    }
    let bytes = exact_game_core::data::encode(layer.chunk_map());
    assert_eq!(bytes.len(), 404);
    for (i, (key, cells)) in layer.chunk_map().iter().enumerate() {
        let start = 66 * i;
        println!(
            "\trows[{start}]= {}\n\trows[{}]= {}",
            key[0],
            start + 1,
            key[1]
        );
        for (j, &cell) in cells.iter().enumerate() {
            if cell != Cell::EMPTY {
                println!("\trows[{}]={}", start + 2 + j, packed(cell));
            }
        }
        let bytes: String = bytes[4 + 200 * i..204 + 200 * i]
            .iter()
            .map(|b| format!("\\x{b:02x}"))
            .collect();
        println!("\tif not gt_encode(row: rows.as_slice().tail({start}).take(66),edit dst: buf.as_mut_slice()): return false\n\tif not buf.as_slice().eq_at(0,b\"{bytes}\"): return false");
    }
    println!("\tif gt_digest(rows: rows.as_slice(),cached: false,edit cache: cache.as_mut_slice())!={}: return false",layer.digest(false));
    println!("\treturn gt_digest(rows: rows.as_slice(),cached: true,edit cache: cache.as_mut_slice())=={}",layer.digest(true));
}

pub fn insertion_and_wrap() {
    let mut layer = Layer::default();
    println!("pub fn test_insert_before_last_slot() -> bool:\n\tvar rows: FixedArray[i32,132]=fixed_new()");
    for (i, (x, y, tile)) in [(15, 7, 1), (0, 0, 2)].into_iter().enumerate() {
        layer.set([x, y], Cell { tile, flags: 0 });
        println!("\tif gt_set(edit rows: rows.as_mut_slice(),used: {},pos: 0,x: {x},y: {y},value: {tile})!=2: return false",i*66);
    }
    for (x, y) in [(7, 7), (15, 7), (0, 0)] {
        println!(
            "\tif gt_get(rows: rows.as_slice(),x: {x},y: {y})!={}: return false",
            packed(layer.get([x, y]))
        );
    }
    println!("\treturn true");
    let mut layer = Layer::default();
    println!("pub fn test_wrapping_page_hash() -> bool:\n\tvar rows: FixedArray[i32,264]=fixed_new()\n\tvar cache: FixedArray[u64,2]=fixed_new()");
    for i in 0..4 {
        layer.set([i * 8, 0], Cell { tile: 1, flags: 0 });
        println!("\trows[{}]={i}\n\trows[{}]=1", 66 * i, 66 * i + 2);
        println!("\tif gt_digest(rows: rows.as_slice().take({}),cached: false,edit cache: cache.as_mut_slice())!={}: return false",(i+1)*66,layer.digest(false));
    }
    println!("\treturn gt_digest(rows: rows.as_slice(),cached: true,edit cache: cache.as_mut_slice())=={}",layer.digest(true));
}
