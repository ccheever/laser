// Independent byte grammar. Feed the public, unmodified Rust doors and
// the native K library the very same frames. No adapter is linked here.
use exact_game_core::{
    compact_save,
    data::{record_id, Data, DecodeError, Writer},
    Identity, InputKind, LoadError, PointerPhase, SaveHeader, Sim, CHANCE_ID,
};
#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("SAVES_ABI"));
}
use k::GcSavesParsed as Parsed;
const SEED: u64 = 0x5a7e_3d20_1215;
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn pick(&mut self, n: u32) -> u32 {
        (self.next() % n as u64) as u32
    }
    fn text(&mut self, w: &mut Writer) {
        let bytes: &[u8] = match self.pick(13) {
            0 => b"",
            1 => b"\x00",
            2 => b"a\r\nb",
            3 => b"\xff",
            4 => b"exact.dev/test",
            5 => "雪".as_bytes(),
            6 => b"\xed\xa0\x80",
            7 => b"\x1f",
            8 => {
                w.u32(u32::MAX);
                return;
            }
            _ => {
                w.str(&self.next().to_string());
                return;
            }
        };
        w.bytes(bytes);
    }
    fn event(&mut self, w: &mut Writer, tick: u64, i: u32) {
        w.u64(if self.pick(8) == 0 {
            tick.wrapping_sub(1)
        } else {
            tick
        });
        w.u8(self.next() as u8);
        let tag = if i < 256 {
            i
        } else if self.pick(16) == 0 {
            self.pick(256)
        } else {
            self.pick(7)
        };
        w.u32(tag);
        match tag {
            0 | 1 | 2 | 5 => {
                self.text(w);
                if tag == 2 {
                    w.u64(self.next())
                }
                if tag == 5 {
                    w.bytes(&self.next().to_le_bytes())
                }
            }
            3 => {
                w.raw(&[0; 20]);
                w.u32(self.pick(6));
                let flag = self.pick(3);
                w.u8(flag as u8);
                if flag == 1 {
                    w.raw(&[0; 24])
                }
            }
            4 => w.bytes(&self.next().to_le_bytes()),
            6 => {
                w.u64(self.next());
                w.u64(self.next())
            }
            _ => {}
        }
    }
    fn pending(&mut self, version: u32, tick: u64, i: u32) -> Vec<u8> {
        let mut w = Writer::new();
        let held = self.pick(6) == 0 && i >= 256;
        w.u32(held as u32);
        if held {
            w.u8(1);
            w.u32(1);
            self.text(&mut w);
            w.u32(1);
            self.text(&mut w);
            w.u64(self.next())
        }
        let n = if i < 256 {
            1
        } else if i % 100000 <= 1 {
            256 + i % 2
        } else {
            1 + self.pick(2)
        };
        w.u32(n);
        for j in 0..n {
            if n >= 256 {
                w.u64(tick);
                w.u8(1);
                w.u32(0);
                w.str(&j.to_string())
            } else {
                self.event(&mut w, tick, i)
            }
        }
        if version != 3 {
            let press = self.pick(7) == 0;
            w.u32(press as u32);
            if press {
                w.u8(1);
                self.text(&mut w);
                w.u64(tick)
            }
            let contact = self.pick(4) == 0;
            w.u32(contact as u32);
            if contact {
                w.raw(&[1, 2, 0, 0, 0, 1])
            }
        }
        if self.pick(5) == 0 {
            let moves = self.pick(2);
            w.u32(moves);
            if moves > 0 {
                self.event(&mut w, tick, i)
            }
            let anchors = self.pick(3);
            w.u32(anchors);
            for _ in 0..anchors {
                w.raw(&[1, 2, 0, 0, 0]);
                w.u64(self.next())
            }
        }
        let mut b = w.into_bytes();
        if i >= 256 {
            self.alter(&mut b)
        }
        b
    }
    fn alter(&mut self, b: &mut Vec<u8>) {
        if b.is_empty() {
            return;
        }
        let at = self.pick(u32::try_from(b.len()).unwrap()) as usize;
        match self.pick(18) {
            0 => b.truncate(at),
            1 => b[at] ^= 1 << self.pick(8),
            2 => b.push(0),
            3 => b[at] = 255,
            _ => {}
        }
    }
    fn frame(&mut self, version: u32, tick: u64, input: &[u8], i: u32, shell: bool) -> Vec<u8> {
        let mut w = Writer::new();
        w.raw(b"EXACT3GS");
        w.u32(version);
        w.u64(self.next());
        w.u64(self.next());
        w.u32(self.next() as u32);
        w.u64(CHANCE_ID);
        let mode = if shell { 0 } else { self.pick(30) };
        match mode {
            1 => {
                for _ in 0..(63 + self.pick(4)) {
                    w.u8(14)
                }
                w.u8(1)
            }
            2 => {
                w.u8(13);
                w.u32(u32::MAX);
                w.u8(12);
                w.u8(2)
            }
            3 | 4 => {
                w.u8(if mode == 3 { 15 } else { 16 });
                w.u64(self.next());
                if mode == 4 {
                    w.u32(1);
                    w.u32(2)
                }
                w.u32(2);
                w.u32(65);
                w.u8(1);
                w.u32(64 + self.pick(3));
                w.u8(14);
                w.u8(9)
            }
            5 => w.u8(i as u8),
            _ => w.u8(self.pick(12) as u8),
        }
        let mut types = vec![];
        for group in 0..2 {
            let n = if shell { 0 } else { self.pick(2 + group * 2) };
            w.u32(n);
            for j in 0..n {
                w.u64(if mode == 6 {
                    0
                } else if mode == 7 {
                    (n - j) as u64
                } else {
                    j as u64
                });
                let tag = match self.pick(12) {
                    0 => i as u8,
                    1 | 2 => 2,
                    3 | 4 if group == 1 => 1,
                    _ => 0,
                };
                w.u8(tag);
                types.push(tag);
                if tag == 1 {
                    w.u64(self.next())
                } else {
                    w.u8(self.pick(12) as u8)
                }
            }
        }
        w.u64(tick);
        w.u64(self.next());
        w.bytes(&self.next().to_le_bytes());
        if types.contains(&1) {
            w.bytes(b"sealed")
        }
        w.bytes(b"");
        for t in types {
            match t {
                1 if mode != 8 => w.bytes(b""),
                2 if mode == 9 => w.bytes(&[1, 0, 0, 0, 16]),
                2 => w.bytes(&[1, 0, 0, 0, 16, 42]),
                _ if mode == 10 => w.bytes(&[3; 512]),
                _ => w.bytes(&self.next().to_le_bytes()),
            }
        }
        w.bytes(input);
        w.bytes(b"messages");
        w.bytes(b"");
        w.u64(self.next());
        let count = if shell { 0 } else { self.pick(4) };
        w.u32(count);
        for j in 0..count {
            match mode {
                11 => w.str("same"),
                12 => w.str(&"abc"[..j as usize]),
                13 => w.str(["ax", "ay", "az"][j as usize]),
                _ => self.text(&mut w),
            }
            w.bytes(&self.next().to_le_bytes());
        }
        let mut b = w.into_bytes();
        if !shell {
            match mode {
                14 => b[8..12].copy_from_slice(&self.next().to_le_bytes()[..4]),
                15 => b[32] ^= 255,
                16 => b.truncate(self.pick(29) as usize),
                17 => b[0] = 0,
                _ => {}
            }
            self.alter(&mut b);
        }
        b
    }
}
fn blob(b: &[u8], at: u32) -> &[u8] {
    let v = &b[at as usize..];
    &v[4..4 + u32::from_le_bytes(v[..4].try_into().unwrap()) as usize]
}
fn word(b: &[u8]) -> u64 {
    u64::from_le_bytes(b[..8].try_into().unwrap())
}
fn check_header(b: &[u8], p: &Parsed, rows: &[u32], h: SaveHeader) {
    assert_eq!(p.code, 0);
    assert_eq!(
        h.identity,
        Identity {
            logic: p.logic,
            content: p.content
        }
    );
    assert_eq!(
        (
            h.tick.0,
            h.seed,
            h.description.tick_rate,
            h.description.chance
        ),
        (p.tick, p.seed, p.hz, CHANCE_ID)
    );
    assert_eq!(h.arguments, blob(b, p.args));
    let mut w = Writer::new();
    h.description.arguments.encode(&mut w);
    assert_eq!(w.into_bytes(), b[40..p.shape_end as usize]);
    assert_eq!(h.description.columns.len(), p.columns as usize);
    assert_eq!(
        h.description.resources.len(),
        (p.resources - p.sealed) as usize
    );
    assert_eq!(h.content.len(), p.sealed as usize);
    assert_eq!(
        h.description.content,
        h.content.iter().map(|x| x.0).collect::<Vec<_>>()
    );
    let mut ordinary = h.description.columns.iter().chain(&h.description.resources);
    let mut sealed = h.content.iter();
    for row in rows
        .chunks_exact(3)
        .take((p.columns + p.resources) as usize)
    {
        let entry = &b[row[0] as usize..row[1] as usize];
        if entry[8] == 1 {
            assert_eq!(sealed.next(), Some(&(word(entry), word(&entry[9..]))))
        } else {
            let (id, shape) = ordinary.next().unwrap();
            assert_eq!(word(entry), *id);
            let mut w = Writer::new();
            shape.encode(&mut w);
            assert_eq!(w.into_bytes(), entry[9..]);
        }
    }
}
// Reassemble every successful parse through the actual K writer. Compare
// all bytes, including compact values and capabilities invisible to inspect.
fn rewrite(b: &[u8], p: &Parsed, rows: &[u32], expected: &[u8]) {
    assert_eq!(p.code, 0);
    let (mut entries, mut shapes, mut values, mut caps) =
        (vec![], Writer::new(), Writer::new(), Writer::new());
    let count = (p.columns + p.resources) as usize;
    for (i, row) in rows
        .chunks_exact(3)
        .take(count + p.caps as usize)
        .enumerate()
    {
        let body = blob(b, row[2]);
        if i >= count {
            caps.bytes(blob(b, row[0]));
            caps.bytes(body);
            continue;
        }
        let e = &b[row[0] as usize..row[1] as usize];
        let digest = if e[8] == 1 { word(&e[9..]) } else { 0 };
        entries.extend([word(e), u64::from(e[8] == 1), digest]);
        if e[8] != 1 {
            shapes.bytes(&e[9..]);
            if e[8] == 2 {
                let mut raw = vec![0; k::gc_section_capacity(body, true).unwrap() as usize];
                assert_eq!(k::gc_lz_decompress(body, &mut raw).unwrap().status, 0);
                values.bytes(&raw)
            } else {
                values.bytes(body)
            }
        }
    }
    let mut dst = vec![0; expected.len() + b.len() + 1024];
    let r = k::gc_saves_write(
        p.logic,
        p.content,
        p.hz,
        p.tick,
        p.seed,
        &b[40..p.shape_end as usize],
        blob(b, p.args),
        blob(b, p.content_args),
        blob(b, p.allocator),
        p.columns,
        &entries,
        &shapes.into_bytes(),
        &values.into_bytes(),
        &[],
        true,
        false,
        true,
        blob(b, p.input),
        blob(b, p.messages),
        blob(b, p.cues),
        p.digest,
        &caps.into_bytes(),
        &mut vec![0; count],
        &mut dst,
    )
    .unwrap();
    assert_eq!(r.status, 0);
    assert_eq!(&dst[..r.length as usize], expected);
}
use k as ks;
include!("adapter/display.rs");

fn refusal(b: &[u8], p: &Parsed, error: LoadError) {
    let at = p.at as usize;
    let id = p.detail;
    let invalid = |what| LoadError::Decode(DecodeError::Invalid { at, what });
    let end = LoadError::Decode(DecodeError::End { at });
    let actual=match p.code {
        1=>LoadError::NotASave,2=>LoadError::Version{saved:p.version},3=>end,
        4=>invalid(match p.why {
            2=>"a length within the bytes",3=>"a count within the bytes",4=>"UTF-8",
            5=>"the end of the value",6=>"a shape",7=>"a shape nested at most 64 deep",
            8=>"unique field tags; give each field its own tag",
            9=>"a count whose entries fit in the remaining bytes",
            10=>"resources in increasing id order; write each resource once in id order",
            11=>"valid compact save section",other=>panic!("reason {other}")
        }),
        5=>LoadError::Chance{saved:id,current:CHANCE_ID},
        6=>LoadError::UnknownStorage{id,storage:p.why as u8},
        7=>LoadError::DuplicateResource{id},8=>LoadError::ContentSection{id},
        9=>LoadError::DuplicateCapability{name:std::str::from_utf8(&b[at..at+p.why as usize]).unwrap().into()},
        10=>match p.why {
            1=>end,2=>invalid("a count within the bytes"),3=>invalid("UTF-8"),4=>invalid("a bool"),
            6|7=>LoadError::Decode(DecodeError::UnknownVariant{tag:u32::try_from(id).unwrap(),ty:if p.why==6 {
                record_id(&PointerPhase::shape())
            } else {record_id(&InputKind::shape())}}),
            8=>invalid("the end of the value"),
            11=>invalid("pending ticks in ascending order, none before the saved tick; queue through Sim::input"),
            12=>invalid("at most 256 buffered or queued actions per player; consume or reduce pending presses"),
            13=>invalid("held pointer moves for an unrun tick; queue other input through Sim::input"),
            14=>invalid("press anchor for a contact that is not held; queue pointer input through Sim::input"),
            15=>invalid("duplicate press anchor for one contact; queue pointer input through Sim::input"),
            16=>invalid("a length within the bytes"),
            760=>LoadError::Content(exact_game_core::data::refusal::Fragment::new("E0760".into(),"E0760",vec![])),
            other=>panic!("event reason {other}, expected {error:?}")
        },
        code=>panic!("code {code}, expected {error:?}"),
    };
    assert_eq!(actual, error);
    let rendered = match actual {
        LoadError::Content(ref e) => e.to_string(),
        _ => save_message(&actual).unwrap(),
    };
    assert_eq!(rendered, error.to_string());
}
fn digest(tick: u64, input: &[u8], caps: &[u8]) -> bool {
    use exact_game_core::data::{Hasher, Reader};
    let actual = k::gc_saves_digest(
        tick,
        60,
        8,
        input,
        2,
        &[3, 7, 8, 0],
        input,
        &[],
        false,
        &[],
        &[],
        42,
        &[12, 0, 8],
        caps,
    )
    .unwrap();
    let expected = (|| -> Result<u64, DecodeError> {
        let inner = |data: &[u8]| {
            let mut h = Hasher::new();
            h.bytes(data);
            h.finish()
        };
        let mut h = Hasher::new();
        for word in [tick, 60, 8, CHANCE_ID] {
            h.u64(word)
        }
        h.bytes(input);
        for word in [2, 3, 7, 8, 0, inner(input), 42, 12, 8] {
            h.u64(word)
        }
        let mut r = Reader::new(caps);
        while !r.is_empty() {
            let name = r.str()?;
            let payload = r.bytes()?;
            if !payload.is_empty() {
                h.str(name);
                h.u64(inner(payload))
            }
        }
        Ok(h.finish())
    })();
    match expected {
        Ok(hash) => {
            assert_eq!((actual.code, actual.value), (0, hash));
            true
        }
        Err(_) => {
            assert_eq!((actual.code, actual.value), (1, 0));
            false
        }
    }
}

mod loans;

fn main() {
    loans::compare();
    for e in [
        LoadError::UnknownComponent { id: 0 },
        LoadError::UnknownResource { id: u64::MAX },
        LoadError::UnknownCapability {
            name: "é".repeat(4096),
        },
        LoadError::ResourceClass {
            id: 42,
            name: "score",
            saved_content: true,
        },
        LoadError::ResourceClass {
            id: 42,
            name: "score",
            saved_content: false,
        },
        LoadError::Mismatch {
            what: "tick rate",
            saved: 15,
            current: 60,
        },
        LoadError::ContentMismatch {
            id: 42,
            name: "map",
            saved: 0,
            current: u64::MAX,
        },
    ] {
        assert_eq!(save_message(&e).unwrap(), e.to_string());
    }
    let mut rng = Rng(SEED);
    let mut done = 0;
    let mut good = [0u32; 8];
    let mut directory=[k::GcParsedEntry::default();100];
    let mut payloads = Rng(SEED + 1);
    let mut rows = [0; 300];
    let mut nodes = [0; 2048];
    let mut scratch = vec![0; 16384];
    while good[1] < 1_000_000 {
        let version = rng.pick(3) + 3;
        let tick = rng.next();
        let input = rng.pending(version, tick, done);
        let b = rng.frame(version, tick, &input, done, false);
        let shell = rng.frame(version, tick, &input, done, true);
        let mut caps = Writer::new();
        payloads.text(&mut caps);
        caps.bytes(&input);
        caps.str("other");
        caps.bytes(&[]);
        let mut caps = caps.into_bytes();
        payloads.alter(&mut caps);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            good[5] += digest(tick, &input, &caps) as u32;
            let h = k::gc_saves_head(&b).unwrap();
            assert_eq!(k::gc_saves_identify(&b).unwrap(),h);
            let id = match h.code {
                0 => {
                    good[0] += 1;
                    Ok(Identity {
                        logic: h.logic,
                        content: h.content,
                    })
                }
                1 => Err(LoadError::NotASave),
                2 => Err(LoadError::Version { saved: h.version }),
                3 => Err(LoadError::Decode(DecodeError::End { at: h.at as usize })),
                _ => unreachable!(),
            };
            assert_eq!(id, Sim::identity_of(&b));
            let hook=k::GcLoadHook{installed:done%5!=0,logic:37,content:91,fault:done%12,..Default::default()};
            let mode=done%3;
            let paths=[h.logic^(done as u64%2),h.content];
            let request=k::gc_saves_select(&hook,&paths,&b,mode).unwrap();
            assert_eq!((request.code,request.report),(h.code,mode==1));
            if let Ok(saved)=id {
                good[7]+=1;
                let found=hook.installed && paths==[saved.logic,saved.content];
                assert_eq!((request.path,request.continued),(found as u32,found));
                assert_eq!((request.logic,request.content),(saved.logic,saved.content));
                assert_eq!(request.stage,if found || mode!=0 {1}else{2});
                if request.stage==1 {
                    let ready=k::gc_saves_prepared(&hook,&request,0,0).unwrap();
                    assert_eq!(ready.stage,3);
                    assert_eq!((ready.logic,ready.content),if found && hook.fault!=11 {(37,91)}else{(saved.logic,saved.content)});
                }
            } else {assert_eq!((request.stage,request.at),(0,h.at));}
            let p = k::gc_saves_parse(&b, false, &mut rows, &mut nodes).unwrap();
            let catalog=k::gc_saves_catalog(&b,false,false,false,true,false,
                &mut rows,&mut nodes,&mut scratch,&mut directory,&[],&mut []).unwrap();
            assert_eq!(p,catalog);
            if catalog.code==0 {
                good[6]+=1;
                for (i,d) in directory.iter().take((p.columns+p.resources+p.caps) as usize).enumerate() {
                    let head=rows[i*3] as usize;
                    let prefix=rows[i*3+2];
                    assert_eq!((d.body,d.size),(prefix+4,blob(&b,prefix).len() as u32));
                    if i<(p.columns+p.resources) as usize {
                        assert_eq!((d.id,d.storage,d.header),(word(&b[head..]),b[head+8] as u32,head as u32+9));
                        if d.storage==1 {assert_eq!(d.digest,word(&b[head+9..]));}
                        else {assert_eq!(d.header+d.width,rows[i*3+1]);}
                    } else {
                        assert_eq!((d.storage,d.header,d.width),(3,head as u32+4,blob(&b,head as u32).len() as u32));
                    }
                }
            }
            match compact_save(&b) {
                Ok(bytes) => {
                    rewrite(&b, &p, &rows, &bytes);
                    good[1] += 1
                }
                Err(e) => refusal(&b, &p, e),
            }
            for (j, capsule) in [false, true].into_iter().enumerate() {
                let p = k::gc_saves_inspect(
                    &b,
                    capsule,
                    true,
                    false,
                    &mut rows,
                    &mut nodes,
                    &mut scratch,
                )
                .unwrap();
                match if capsule {
                    Sim::inspect_capsule(&b)
                } else {
                    Sim::inspect(&b)
                } {
                    Ok(header) => {
                        check_header(&b, &p, &rows, header);
                        good[j + 2] += 1
                    }
                    Err(e) => refusal(&b, &p, e),
                }
            }
            let status =
                k::gc_saves_input(&input, tick, version, false, true, false, &mut scratch).unwrap();
            let p = k::gc_saves_inspect(
                &shell,
                false,
                true,
                false,
                &mut rows,
                &mut nodes,
                &mut scratch,
            )
            .unwrap();
            assert_eq!(status, if p.why == 16 { 2 } else { p.why });
            match Sim::inspect(&shell) {
                Ok(header) => {
                    check_header(&shell, &p, &rows, header);
                    good[4] += 1
                }
                Err(e) => refusal(&shell, &p, e),
            }
        }));
        if result.is_err() {
            eprintln!(
                "seed={SEED} index={done} frame={b:02x?} shell={shell:02x?} caps={caps:02x?}"
            );
            std::process::exit(1)
        }
        done += 1;
    }
    for (name, n) in [
        "head",
        "parse",
        "inspect",
        "inspect_capsule",
        "input",
        "digest",
        "catalog",
        "select",
    ]
    .into_iter()
    .zip(good)
    {
        println!("{name} {done} {n} {}", done - n);
    }
    println!("write {} {} 0", good[1], good[1]);
}
