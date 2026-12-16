const SEED: u64 = 0xd155_15ec_7a11_2026;
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        x ^ (x >> 31)
    }
    fn n(&mut self, n: usize) -> usize {
        self.next() as usize % n
    }
    fn pick<'a>(&mut self, values: &[&'a str]) -> &'a str {
        values[self.n(values.len())]
    }
}

#[derive(Default)]
struct Compare {
    work: Vec<u8>,
    tape: Vec<u32>,
    dst: Vec<u8>,
    totals: BTreeMap<&'static str, [usize; 3]>,
}
impl Compare {
    // Derive expected offsets and replacement bytes from Rust's typed
    // encoder. For a successful publication lend the actual K output.
    fn leases(&mut self, i: usize, m: &ModuleSchema, published: bool, replacement: &ModuleSchema) {
        let shape = [27,41,42][i%3];
        let nested = shape!=27;
        let start = if nested { 5 } else { 0 };
        let meta = vec![(&m.package_id,&m.doc)];
        let defaults = vec![("view",vec![("title",serde_json::to_string(&m.doc).unwrap())])];
        let frame = |v: &ModuleSchema| if nested { (v,&meta,&defaults).ms_bytes() } else { v.ms_bytes() };
        let mut src = frame(m);
        let last = start + m.ms_bytes().len();
        if published {
            src[start..last].copy_from_slice(&self.dst[..last-start]);
        }
        let bad = match i%11 {
            0 => { src.pop(); true },
            1 => { src[start+4]=0; true },
            2 => { src[start+5..start+9].fill(255); true },
            _ => false,
        };
        let mut lease = schema_k::schema_lease(&src,shape).unwrap();
        let none = u32::MAX;
        let fields = [lease.shape,lease.end,lease.schema,lease.schema_end,lease.uses,lease.origins,lease.defaults];
        let expected = if bad { [0,0,none,none,none,none,none] } else {
            [shape,src.len() as u32,start as u32,last as u32,
             if shape==41 {last as u32} else {none}, if shape==42 {last as u32} else {none},
             if nested {(last+meta.ms_bytes().len()) as u32} else {none}]
        };
        assert_eq!(fields,expected,"lease {i}");
        self.totals.entry("schema_lease").or_default()[bad as usize]+=1;
        let forged = i%13==0;
        if forged { lease.schema_end+=1; }
        let index = (i%17) as u32;
        let invalid = bad || forged || index>=15;
        let offset = if invalid { none } else {
            let mut pos = start+5;
            for _ in 0..index {
                pos+=4+u32::from_le_bytes(src[pos..pos+4].try_into().unwrap()) as usize;
            }
            pos as u32
        };
        assert_eq!(schema_k::schema_lease_field(&src,&lease,index).unwrap(),offset,"field {i}");
        self.totals.entry("schema_lease_field").or_default()[invalid as usize]+=1;
        let mut edit = replacement.ms_bytes();
        let invalid = bad || forged || i%19==0;
        if i%19==0 { edit.pop(); }
        let want = frame(replacement);
        let short = i%7==0;
        let mut dst=vec![0x55;want.len()-short as usize];
        let n=schema_k::schema_lease_replace(&src,&lease,&edit,&mut dst).unwrap();
        if invalid || short {
            assert_eq!(n,if invalid {-2} else {-1},"replace {i}");
            assert!(dst.iter().all(|b| *b==0x55));
        } else {
            assert_eq!(n,want.len() as i64);
            assert_eq!(dst,want,"replace {i}");
        }
        self.totals.entry("schema_lease_replace").or_default()[(invalid || short) as usize]+=1;
    }

    fn check(
        &mut self,
        job: &'static str,
        s: &[u8],
        expected: Option<Result<String, String>>,
        input: impl std::fmt::Debug,
    ) {
        use schema_k::*;
        let result = loop {
            let n = self.work.len().max(4096);
            self.work.resize(n, 0);
            self.tape.resize(n, 0);
            self.dst.resize(n, 0);
            let (w, t, d) = (&mut self.work, &mut self.tape, &mut self.dst);
            let r = match job {
                "module_schema_from_toml" => ms_module_schema_from_toml(s, w, t, d),
                "protocol_schema_from_toml" => ms_protocol_schema_from_toml(s, w, t, d),
                "materialize" => ms_materialize(s, w, d),
                "parse_read" => ms_parse_read(s, w, d),
                "assemble_android_manifest" => ms_assemble_android_manifest(s, d),
                "swift_pins" => ms_swift_pins(s, w, t, d),
                "apple_access" => ms_apple_access(s, w, d),
                "android_permissions" => ms_android_permissions(s, w, d),
                "protocol_routes" => ms_protocol_routes(s, w, d),
                "slug" => ms_slug(s, d),
                "valid_scheme" => ms_valid_scheme(s, d),
                "package_short_name" => ms_package_short_name(s, d),
                _ => unreachable!(),
            }
            .unwrap_or_else(|e| panic!("{job} {input:?} trapped {e:?}"));
            if r != -1 {
                break r;
            }
            let next=n.saturating_mul(2).min(u32::MAX as usize);
            assert!(next>n, "schema output exceeds ABI");
            self.work.resize(next, 0);
        };
        let (kind, want) = match expected {
            Some(Ok(v)) => (0, v),
            Some(Err(e)) => (1, e),
            None => (2, String::new()),
        };
        let want = if job == "materialize" {
            (0..want.len()).step_by(2).map(|i|u8::from_str_radix(&want[i..i+2],16).unwrap()).collect::<Vec<_>>()
        } else { want.into_bytes() };
        let n = want.len() as i64;
        let counts = self.totals.entry(job).or_default();
        if result != [n, -3 - n, -2][kind] || self.dst.get(..want.len()) != Some(want.as_slice()) {
            let len = if result >= 0 {
                result
            } else {
                (-3 - result).max(0)
            } as usize;
            panic!(
                "seed={SEED} {job} #{} input={input:?}\nRust {kind} {want:?}\nK {result} {:?}",
                counts.iter().sum::<usize>(),
                String::from_utf8_lossy(&self.dst[..len])
            );
        }
        counts[kind] += 1;
    }
}
fn toml_case(r: &mut Rng, i: usize) -> String {
    let name = format!("a{:x}", r.next());
    let pad = r.pick(&["", " ", "  ", "\t"]);
    let nl = r.pick(&["\n", "\r\n", "\n\n"]);
    let key = r.pick(&["package_id", "kind", "extra", "name", "version", "doc"]);
    let word = r.pick(&["x", "", "雪", "α", "a\\nb", "foo.bar", "0", "false"]);
    let value = r.pick(&["true", "23", "-7", "3.14", "'str'", "[1,2]", "{a=1}"]);
    let base = format!(
        "package_id{pad}={pad}'local/{name}'{nl}kind='app-local'{nl}slices=[]{nl}providers=[]{nl}"
    );
    let float = [
        "nan", "-nan", "+nan", "inf", "-inf", "+inf", "0.0", "-0.0", "-12.5", "1e25",
    ];
    match r.n(30) {
        0..=2=>audit_float(r.pick(&float),r.pick(&float)).replace("acme/demo",&name),
        3=>format!("[{name}]{nl}x{pad}={value}{nl}x.y{pad}=2{nl}"),
        4=>format!("{key}{pad}={pad}\"\"\"{nl}{name}{word}{nl}"),
        5=>format!("{name}={pad}\"{word}{}end\"{nl}",char::from((i%32) as u8)),
        6=>format!("{name}={{ kind = 'list'{nl}{pad}max_len = {} }}",r.next() as u32),
        7=>{let n=[1,2,3,8,79,80,81,82][r.n(8)];
            format!("{name}={}{}{}", "[".repeat(n),i,"]".repeat(n))},
        8=>format!("{base}doc = \"\"\"{nl}{name}{nl}{word}\"\"\"{nl}"),
        9=>format!("{base}[[slices]]{nl}name='{name}'{nl}"),
        10=>format!("{key}{pad}={pad}{value}{nl}# {name}"),
        11=>format!("{base}{key}={value}{nl}"),
        12=>format!("{name}=[{value}{nl}{pad}42]"),
        13=>format!("[{name}]{nl}x={value}{nl}x={value}"),
        14=>format!("package_id='{name}'{nl}kind='{word}'{nl}"),
        15=>format!("{base}doc={pad}'{word}'"),
        16=>format!("{base}[[published_values]]{nl}name='{name}'{nl}slice='s'{nl}type={{kind='int',min=-{},max={}}}",r.n(10000),r.n(10000)),
        17=>format!("{base}# {name}{nl}extra = {{ x=[1, 2], y = '{word}' }}"),
        18=>format!("{name} = [{value}, {nl} {value}, ]"),
        19=>format!("{name} = {{ x={value}, {nl} y={value} }}"),
        20=>format!("{name} = \"{word}\\q\"{nl}"),
        21=>format!("{name} = [ {value}, # test{nl} {value}"),
        22=>format!("[{name}{nl}{key}={value}"),
        23=>format!("{base}[[published_values]]{nl}name='{name}'{nl}slice='s'{nl}type={{kind='list', item={{kind='int'}}, max_len={} }}",r.next() as u32),
        24=>format!("{base}doc=\"{}\"",word.repeat([0,1,4,32,255][r.n(5)])),
        25=>format!("{base}doc={pad}'''{nl}{name}{nl}{word}'''"),
        26=>format!("{name}={pad}'{word}{}z'",char::from((i%32) as u8)),
        27=>format!("{name} = {{ nested = {{ k = {value} }} }}{nl}"),
        _=>base,
    }
}
fn contract_case(r: &mut Rng) -> String {
    let id = format!("v{:x}", r.next());
    let ty = r.pick(&[
        "int", "bool", "boolean", "bytes", "number", "string", "Unknown",
    ]);
    let wrap = r.pick(&["", "[]", "?", "[][]", "[4]", "[0]", "?[]"]);
    let nl = r.pick(&["\n", "\n\n", "\r\n"]);
    let indent = r.pick(&["  ", "    ", "   "]);
    let size = [
        0u64,
        1,
        15,
        16,
        17,
        4294967294,
        4294967295,
        4294967296,
        4294967297,
        r.next(),
    ][r.n(10)];
    match r.n(25){
        0=>format!("type Row = {{{nl}{indent}{id}: {ty}?[],{nl}  b: string,{nl}}}{nl}module:{nl}  value x: Row{nl}"),
        1=>format!("type Broken = {{{nl}use local/{id} {{ A, B }}{nl}module:{nl}"),
        2=>format!("use local/{id} {{ Item }}{nl}module:{nl}"),
        3=>format!("module:{nl}  stream {id}: {ty} lossless({size}){nl}"),
        4=>format!("module:{nl}  value {id}: {ty}[{size}]{nl}"),
        5=>format!("module:{nl}  value {id}: option<{ty}{wrap}>{nl}"),
        6=>format!("type Row = {{{nl}  {id}: {ty},{nl}}}{nl}module:{nl}  value x: Row"),
        7=>format!("use Item from \"local/{id}\"{nl}module:{nl}  value x: Item"),
        8=>format!("module:{nl}  fn {id}(a: {ty}): string"),
        9=>format!("module:{nl}  {id}: {ty}"),
        10=>format!("type {id} = {{ a: {ty} }}"),
        11=>format!("module:{nl}  value {id}: {ty}{}", "[]".repeat([0,1,2,16,32,122,123,127,128,129][r.n(10)])),
        12=>format!("module:{nl}  view scan-{id}:{nl}    prop active: boolean = true"),
        13=>format!("module:{nl}  value {id}: {ty}{nl}  value {id}: int"),
        14=>format!("module:{nl}  async {id}(x: {ty}): {ty}"),
        15=>format!("module:{nl}  requires media.camera{nl}  value {id}: {ty}"),
        16=>format!("use A, B from \"local/{id}\"{nl}module:{nl}  value x: A"),
        17=>format!("type Row = {{{nl}  a: int,{nl}  {id}: {ty}?[],{nl}}}{nl}module:"),
        18=>format!("use {id} from local/a{nl}module:"),
        19=>format!("module:{nl}  value {id}: {ty}[]{wrap}"),
        20=>format!("module:{nl}  value {id}: option<{}int{}", "option<".repeat(3),">".repeat(4)),
        _=>format!("module:{nl}{indent}value {id}: {ty}{wrap}{nl}"),
    }
}
fn doc_case(r: &mut Rng, i: usize) -> Vec<u8> {
    let name = format!("n{:x}", r.next());
    let scheme = r.pick(&["A", "a", "https", "0", "a-b", "a+5", "a:", "x", "雪", ""]);
    let url = r.pick(&["/r/%s", "//%s", "/%s#x", "/%s/%s", "", "/a/é/%s"]);
    let id = r.pick(&["é", "A", "", "a", "ß", "δοκιμή"]);
    let mut doc = json!({
        "protocol_handlers":[{"protocol":scheme,"url":url}],
        "pins":[{"identity":id,"state":{"revision":name}}],
        "grants":["media.camera","auth.redirect"],
        "host":{"ios":{"urlSchemes":[scheme]}},
        "apple":{"permissions":{"NSCameraUsageDescription":name}},
        "android":{"permissions":["android.permission.CAMERA"]}
    });
    match if i < 256 { 8 } else { r.n(14) } {
        0 => doc["pins"] = json!([{"identity":id},{"identity":"a"}]),
        1 => doc["pins"] = json!([{"state":null}]),
        2 => doc["grants"] = json!([]),
        3 => doc["protocol_handlers"] = json!(false),
        4 => {
            doc["protocol_handlers"] =
                json!([{"protocol":scheme,"url":url},{"protocol":"a","url":"/%s"}])
        }
        5 => doc = json!({"unused":name}),
        6 => doc["android"]["permissions"] = json!(["x", null]),
        7 => doc["apple"]["permissions"]["NSCameraUsageDescription"] = json!("  \n"),
        8 => {
            let mut bytes = format!("{{\"{name}\":\"").into_bytes();
            bytes.push(i as u8);
            bytes.extend_from_slice(b"\"}");
            return bytes;
        }
        9 => return format!("{{\"{name}\":[1,").into_bytes(),
        10 => {
            let n = [0, 1, 5, 32, 126, 127, 128][r.n(7)];
            return format!("{{\"{name}\":{}1{}}}", "[".repeat(n), "]".repeat(n)).into_bytes();
        }
        11 => return serde_json::to_vec_pretty(&doc).unwrap(),
        _ => {}
    }
    serde_json::to_vec(&doc).unwrap()
}
fn main() {
    let iterations = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut r = Rng(SEED);
    let mut c = Compare::default();
    let mut schema = sample_media_schema();
    schema.slices[0].contributions.clear();
    let permissions = vec!["android.permission.CAMERA".to_string()];
    let id = "local/scanner";
    let grants = [
        GrantSpec::Capability {
            name: "media.camera".into(),
        },
        GrantSpec::Capability {
            name: "auth.redirect".into(),
        },
    ];
    let mut published = ModuleSchema::from_toml(&audit_float("0.0","1.0")).unwrap();
    let replacement = published.clone();
    let mut frames = Rng(SEED ^ 0x42);
    for i in 0..iterations {
        let bits = frames.next();
        published.package_id = format!("local/demo{bits:x}");
        published.doc = frames.pick(&["a\\b", "\u{0}","雪","inf","\"NaN\"","true",""]).to_owned();
        let x = f64::from_bits(bits);
        published.published_values[0].ty = TypeRef::Float {
            min: x.is_finite().then_some(x), max: Some(-(i as f64)),
        };
        for _ in 0..frames.n(4) {
            let ty = published.published_values[0].ty.clone();
            published.published_values[0].ty = if frames.n(2)==0 {
                TypeRef::Option { inner: Box::new(ty) }
            } else {
                TypeRef::List { item: Box::new(ty), max_len: Some(frames.next() as u32) }
            };
        }
        let wire = serde_json::to_string(&published).unwrap();
        let mut tag = (i / 8) as u8;
        if i % 8 != 0 || matches!(tag, 29|32|37|41|42|48) { tag = 27; }
        let frame = publication(tag, &wire);
        c.check("materialize", &frame, (tag == 27).then(|| Ok(row_hex(&published))), (tag,&wire));
        c.leases(i, &published, tag==27, &replacement);
        let text = toml_case(&mut r, i);
        let encode = |wire: String, m: &ModuleSchema| {
            if matches!(
                m.published_values.first().map(|p| &p.ty),
                Some(TypeRef::Float { .. })
            ) {
                float_wire(wire, m)
            } else {
                wire
            }
        };
        c.check(
            "module_schema_from_toml",
            text.as_bytes(),
            Some(
                ModuleSchema::from_toml(&text)
                    .map(|m| encode(serde_json::to_string(&m).unwrap(), &m)),
            ),
            &text,
        );
        c.check(
            "protocol_schema_from_toml",
            text.as_bytes(),
            Some(
                ProtocolSchema::from_toml(&text)
                    .map(|p| encode(serde_json::to_string(&p).unwrap(), &p.schema)),
            ),
            &text,
        );
        let text = contract_case(&mut r);
        c.check(
            "parse_read",
            &(id, &text).ms_bytes(),
            Some(contract(&text, id)),
            &text,
        );
        let path = r.pick(&["local/", "@exact/", "", "local//", "app/"]);
        let tag = r.pick(&["", "-", "/", "ä", "A", "\n", " ", "a+b.", "a", "_"]);
        let name = format!("{path}{tag}{:x}", r.next());
        let scheme = format!("{tag}{:x}", r.next());
        c.check(
            "valid_scheme",
            scheme.as_bytes(),
            Some(Ok(u8::from(valid_scheme(&scheme)).to_string())),
            &scheme,
        );
        c.check(
            "slug",
            name.as_bytes(),
            Some(local::slug(&name).map(String::from)),
            &name,
        );
        c.check(
            "package_short_name",
            name.as_bytes(),
            Some(
                export::package_short_name(&name)
                    .map(String::from)
                    .ok_or_else(String::new),
            ),
            &name,
        );
        let start = r.pick(&[
            "<application>",
            "<application",
            "<application\nx='>'>",
            "<app>",
            "",
        ]);
        let end = r.pick(&["</application>", "</application>", "</application>", ""]);
        let base = format!("<manifest>{start}{tag}{name}{end}</manifest>");
        let xml = format!(
            "{}<x/>{tag}{}",
            r.pick(&["", "<application>", "<application\n >"]),
            end
        );
        let entry = BundleContribution::AndroidManifestFragment {
            path: "x.xml".into(),
            xml,
        };
        let mut items = vec![
            entry.clone(),
            BundleContribution::AndroidPermission { name: name.clone() },
        ];
        if r.n(2) == 0 {
            items.push(entry)
        }
        c.check(
            "assemble_android_manifest",
            &wire::manifest(&base, &items),
            Some(android::assemble_android_manifest(&base, &items)),
            (&base, &items),
        );
        let bytes = doc_case(&mut r, i);
        let raw = || rows::Raw(&bytes);
        let input = || String::from_utf8_lossy(&bytes);
        c.check(
            "protocol_routes",
            &raw().ms_bytes(),
            Some(
                memory::protocol_routes(&bytes)
                    .map(|m| fields(m.into_iter().flat_map(|(k, v)| [k, v]))),
            ),
            (&bytes, input()),
        );
        let pins = memory::swift_pins(&bytes).map(|m| {
            let doc: Value = serde_json::from_slice(&bytes).unwrap();
            fields(doc["pins"].as_array().unwrap().iter().flat_map(|p| {
                let key = p["identity"].as_str().unwrap().to_lowercase();
                [key.clone(), m[&key].clone()]
            }))
        });
        c.check(
            "swift_pins",
            &("Package.resolved", raw()).ms_bytes(),
            Some(pins),
            (&bytes, input()),
        );
        let need = &grants[..1 + r.n(2)];
        let apple = memory::apple_access(&bytes, id, Target::Ios, need).map(|a| {
            let mut v = vec![a.names.len().to_string()];
            v.extend(a.names);
            for key in ["NSCameraUsageDescription", "NSMicrophoneUsageDescription"] {
                v.push(a.purposes.get(key).cloned().unwrap_or_default());
            }
            v.extend(a.schemes);
            fields(v)
        });
        c.check(
            "apple_access",
            &(id, Target::Ios, need, raw()).ms_bytes(),
            Some(apple),
            (&bytes, input(), need),
        );
        let s = (&schema.package_id, &schema.slices, &permissions, raw()).ms_bytes();
        let answer = memory::android_permissions(&bytes, &mut schema, &permissions).map(|_| {
            fields(
                schema.slices[0]
                    .contributions
                    .iter()
                    .map(|item| match item {
                        BundleContribution::AndroidPermission { name } => name.clone(),
                        _ => unreachable!(),
                    }),
            )
        });
        c.check("android_permissions", &s, Some(answer), (&bytes, input()));
        schema.slices[0].contributions.clear();
    }
    println!(
        "{}",
        json!({"seed":SEED,"outcomes":["ok","err","panic"],"entries":c.totals})
    );
}
