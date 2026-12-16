// Generated hybrid APKs for verify_hybrid_with. This module is appended to
// hybrid_verify_tests.rs in two staged copies, the unmodified Rust tree and
// the adapter overlay; each copy writes one line per case and check.py
// compares the files. Inputs come only from the case index, so both sides see
// the same bytes.
mod generated_cases {
    use super::*;
    use std::io::Write;

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn below(&mut self, n: usize) -> usize {
            (self.next() % n as u64) as usize
        }
        fn chance(&mut self, percent: u64) -> bool {
            self.next() % 100 < percent
        }
    }

    struct Item {
        name: Vec<u8>,
        data: Vec<u8>,
        method: u16,
        flags: u16,
        ulen: Option<u32>,
    }

    fn item(name: &str, data: Vec<u8>) -> Item {
        Item { name: name.as_bytes().to_vec(), data, method: 0, flags: 0, ulen: None }
    }

    fn zip(items: &[Item], signed: bool) -> Vec<u8> {
        let mut out = Vec::new();
        let mut records = Vec::new();
        for it in items {
            let offset = out.len() as u32;
            let ulen = it.ulen.unwrap_or(it.data.len() as u32);
            out.extend_from_slice(b"PK\x03\x04");
            out.extend_from_slice(&20u16.to_le_bytes());
            out.extend_from_slice(&it.flags.to_le_bytes());
            out.extend_from_slice(&it.method.to_le_bytes());
            out.extend_from_slice(&[0u8; 8]);
            out.extend_from_slice(&(it.data.len() as u32).to_le_bytes());
            out.extend_from_slice(&ulen.to_le_bytes());
            out.extend_from_slice(&(it.name.len() as u16).to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&it.name);
            out.extend_from_slice(&it.data);
            let mut central = Vec::new();
            central.extend_from_slice(b"PK\x01\x02");
            central.extend_from_slice(&20u16.to_le_bytes());
            central.extend_from_slice(&20u16.to_le_bytes());
            central.extend_from_slice(&it.flags.to_le_bytes());
            central.extend_from_slice(&it.method.to_le_bytes());
            central.extend_from_slice(&[0u8; 8]);
            central.extend_from_slice(&(it.data.len() as u32).to_le_bytes());
            central.extend_from_slice(&ulen.to_le_bytes());
            central.extend_from_slice(&(it.name.len() as u16).to_le_bytes());
            central.extend_from_slice(&[0u8; 12]);
            central.extend_from_slice(&offset.to_le_bytes());
            central.extend_from_slice(&it.name);
            records.push(central);
        }
        if signed {
            out.extend_from_slice(&32u64.to_le_bytes());
            out.extend_from_slice(&[0u8; 8]);
            out.extend_from_slice(&32u64.to_le_bytes());
            out.extend_from_slice(b"APK Sig Block 42");
        }
        let cd_offset = out.len() as u32;
        for rec in &records {
            out.extend_from_slice(rec);
        }
        let cd_size = out.len() as u32 - cd_offset;
        out.extend_from_slice(b"PK\x05\x06\0\0\0\0");
        out.extend_from_slice(&(records.len() as u16).to_le_bytes());
        out.extend_from_slice(&(records.len() as u16).to_le_bytes());
        out.extend_from_slice(&cd_size.to_le_bytes());
        out.extend_from_slice(&cd_offset.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out
    }

    const WORLDS: [&str; 7] = ["plant-life", "w", "a\"b\\c", "wörld", "tab\there", "new\nline", "ctl\u{1}\r\0\u{7f}"];
    const IMAGES: [&str; 8] = [".png", ".JPG", ".jpeg", ".webp", ".gif", ".bmp", ".heic", ".HEIF"];

    fn bytes(rng: &mut Rng, max: usize) -> Vec<u8> {
        let n = rng.below(max + 1);
        (0..n).map(|_| rng.next() as u8).collect()
    }

    fn extra(rng: &mut Rng, world: Option<&str>) -> Item {
        let w = world.unwrap_or(WORLDS[rng.below(WORLDS.len())]);
        let other = WORLDS[rng.below(WORLDS.len())];
        let small = bytes(rng, 6);
        let font = [&b"{}"[..], b"{\"a\":[1]}", b"[]", b"{", b"", b"null", b"\"s\""][rng.below(7)].to_vec();
        let pick = rng.below(48);
        match pick {
            0 => item("assets/ExactResources.json", b"{}".to_vec()),
            1 => item("res/layout/main.xml", small),
            2 => item(["res/x", "res//a", "res/a/", "res/.a/b", "res/a/b/c"][rng.below(5)], small),
            3 => item("assets/app.plan.admission.json", small),
            4 => item("assets/vectors.bin", small),
            5 => item("assets/ExactModules.json", small),
            6 => item("assets/app.ibc", small),
            7 => item("assets/launch.exls", small),
            8 => item("assets/font-stacks.json", font),
            9 => item("assets/exact-origin.txt", small),
            10 => item(["classes2.dex", "classes3.dex", "classes1.dex", "classes02.dex", "classesX.dex", "Classes.dex", "classes10.dex"][rng.below(7)], minimal_dex("Lexact/android/Extra;")),
            11 => item("lib/arm64-v8a/libexact_surface.so", elf(PAGE)),
            12 => item("assets/world.name", w.as_bytes().to_vec()),
            13 => item(&format!("assets/{w}.shaders"), valid_shader_bundle()),
            14 => item(&format!("assets/{other}.shaders"), small),
            15 => item(&format!("assets/{w}.assets"), small),
            16 => item(&format!("assets/{other}.assets"), small),
            17 | 18 | 19 => {
                let dir = ["", "sub/", "a/b/", "./", "../", ".git/", "x//"][rng.below(7)];
                item(&format!("assets/app_assets/{dir}p{}{}", rng.below(9), IMAGES[rng.below(8)]), small)
            }
            20 | 21 => item(&format!("assets/app_assets/clip{}{}", rng.below(9), [".mp4", ".M4V", ".mov"][rng.below(3)]), small),
            22 | 23 => item(&format!("assets/app_assets/face{}{}", rng.below(9), [".ttf", ".OTF", ".woff"][rng.below(3)]), small),
            24 => item(["META-INF/MANIFEST.MF", "assets/other.txt", "lib/x86/libexact_android.so", "assets/app_assets/", "assets/app_assets/x\\y.png", "assets/.shaders", "assets/.assets"][rng.below(7)], small),
            25 => item("lib/arm64-v8a/libexact_android.so", elf(PAGE)),
            26 => item("AndroidManifest.xml", small),
            27 => item("resources.arsc", small),
            28 => item("assets/app.plan", small),
            29 => Item { name: vec![b'a', 0xff, b'b'], data: small, method: 0, flags: 0, ulen: None },
            30 => item("classes.dex", minimal_dex("Lexact/android/ExactActivity;")),
            31 => item("res/drawable/icon.png", small),
            32 | 33 => {
                // A surface library carrying one WGSL marker (or a near miss).
                let marker = ["@vertex", "@fragment", "@compute", "@workgroup_size", "fn vs_main", "fn fs_main", "@group(", "@binding(", "var<uniform>", "var<storage", "fn exact_cloud_transmittance", "fn fx_translucency", "fn exact_road_elevation", "fn particle_picture", "fn sdf_box", "lit_payloads[", "@verte", "fn  vs_main"][rng.below(18)];
                let mut so = elf(PAGE);
                so.extend_from_slice(marker.as_bytes());
                item("lib/arm64-v8a/libexact_surface.so", so)
            }
            34 | 35 => {
                // A known entry stored with a compression method.
                let names = ["assets/vectors.bin", "assets/ExactModules.json", "assets/app.ibc", "assets/launch.exls", "assets/font-stacks.json", "assets/world.name", "lib/arm64-v8a/libexact_surface.so", "assets/ExactResources.json", "assets/app_assets/c.mp4", "assets/app_assets/f.ttf", "assets/app_assets/i.png", "resources.arsc", "classes2.dex", "assets/app.plan", "lib/arm64-v8a/libexact_android.so"];
                let name = names[rng.below(names.len())];
                let mut it = item(name, if name.ends_with(".so") { elf(PAGE) } else { small });
                it.method = 8;
                it
            }
            36 => {
                let mut it = item(&format!("assets/{w}.{}", ["shaders", "assets"][rng.below(2)]), small);
                it.method = 8;
                it
            }
            _ => {
                let base = ["res/raw/r", "assets/app_assets/i", "res/values/v"][rng.below(3)];
                item(&format!("{base}{}.png", rng.below(1000)), small)
            }
        }
    }

    fn mutate(rng: &mut Rng, items: &mut [Item]) {
        if items.is_empty() {
            return;
        }
        let k = rng.below(items.len());
        match rng.below(5) {
            0 => items[k].method = [8, 1, 0xffff][rng.below(3)],
            1 => items[k].data.clear(),
            2 => items[k].ulen = Some(if rng.chance(50) { 0 } else { 7 }),
            3 => items[k].flags = [8, 1, 9][rng.below(3)],
            _ => {
                if !items[k].data.is_empty() {
                    let j = rng.below(items[k].data.len());
                    items[k].data[j] ^= 0x41;
                }
            }
        }
    }

    pub(crate) struct Case {
        pub(crate) apk: Vec<u8>,
        pub(crate) world: Option<String>,
        pub(crate) cleartext: bool,
        pub(crate) post: Option<Post>,
    }

    // What the checks after the walk see: tool output and options.
    pub(crate) struct Post {
        exports: String,
        dynsym: Option<String>,
        symbols: String,
        needed: String,
        surface_needed: String,
        shader_err: Option<String>,
        inspect_err: Option<String>,
        debuggable: bool,
        opts: HybridVerifyOptions,
    }

    fn multi_class_dex(descriptors: &[&str]) -> Vec<u8> {
        let n = descriptors.len() as u32;
        let string_ids_off = 0x70usize;
        let type_ids_off = string_ids_off + descriptors.len() * 4;
        let class_defs_off = type_ids_off + descriptors.len() * 4;
        let mut data_off = class_defs_off + descriptors.len() * 32;
        let mut string_offsets = Vec::new();
        let mut blob = Vec::new();
        for desc in descriptors {
            string_offsets.push(data_off as u32);
            blob.push(desc.len() as u8);
            blob.extend_from_slice(desc.as_bytes());
            blob.push(0);
            data_off += desc.len() + 2;
        }
        let mut dex = vec![0u8; data_off.max(256)];
        dex[..8].copy_from_slice(b"dex\n039\0");
        let len = dex.len() as u32;
        dex[0x20..0x24].copy_from_slice(&len.to_le_bytes());
        dex[0x24..0x28].copy_from_slice(&0x70u32.to_le_bytes());
        dex[0x28..0x2c].copy_from_slice(&0x1234_5678u32.to_le_bytes());
        dex[0x38..0x3c].copy_from_slice(&n.to_le_bytes());
        dex[0x3c..0x40].copy_from_slice(&(string_ids_off as u32).to_le_bytes());
        dex[0x40..0x44].copy_from_slice(&n.to_le_bytes());
        dex[0x44..0x48].copy_from_slice(&(type_ids_off as u32).to_le_bytes());
        dex[0x60..0x64].copy_from_slice(&n.to_le_bytes());
        dex[0x64..0x68].copy_from_slice(&(class_defs_off as u32).to_le_bytes());
        for (i, off) in string_offsets.iter().enumerate() {
            let s = string_ids_off + i * 4;
            dex[s..s + 4].copy_from_slice(&off.to_le_bytes());
            let t = type_ids_off + i * 4;
            dex[t..t + 4].copy_from_slice(&(i as u32).to_le_bytes());
            let c = class_defs_off + i * 32;
            dex[c..c + 4].copy_from_slice(&(i as u32).to_le_bytes());
        }
        let start = class_defs_off + descriptors.len() * 32;
        dex[start..start + blob.len()].copy_from_slice(&blob);
        dex
    }

    // Plans with inline SVG (and its canonical vectors) and with app sources
    // (and real bytecode), compiled once a process.
    fn svg_plan() -> &'static (Vec<u8>, Vec<u8>) {
        static PLAN: std::sync::OnceLock<(Vec<u8>, Vec<u8>)> = std::sync::OnceLock::new();
        PLAN.get_or_init(|| {
            let plan = compile_android_plan_bytes("component App:\n  view:\n    main:\n      svg(viewBox=\"0 0 16 16\", width=16, height=16):\n        rect(x=1, y=1, width=14, height=14, fill=\"#2563eb\")\n");
            let baked = exact_vector::bake(&exact_plan::Plan::decode(&plan).unwrap()).unwrap();
            (plan, baked)
        })
    }

    fn ibc_plan() -> &'static (Vec<u8>, Vec<u8>) {
        static PLAN: std::sync::OnceLock<(Vec<u8>, Vec<u8>)> = std::sync::OnceLock::new();
        PLAN.get_or_init(|| {
            let plan = compile_android_plan_bytes("type Greeting = { message: string }\ncomponent App:\n  resource greeting = greet(\"world\") as shape Greeting else empty()\n  view:\n    main:\n      text(greeting.message)\n");
            let ibc = exact_js_ibex_compile::compile_module("app.ts", "export function greet(name: string): { message: string } { return { message: `hi ${name}` }; }").unwrap();
            (plan, ibc.bytes)
        })
    }

    // One class at most from the native-view family, and one IbexNative
    // export at most on a plan without app sources: Rust reports the first
    // match in HashSet order, which differs between processes.
    const VIEW_FAMILY: [&str; 36] = [
        "ExactNativeViewHost", "ExactModule", "ExactNativeInstance", "ExactNativeEvents", "ExactNativeContainer",
        "app/GeneratedExactModuleEntry", "ExactNativeViewHostStubKt", "ExactModuleEntry", "ExactModuleContext", "ExactTicket",
        "ExactFrameTick", "ExactNativeFactory", "ExactNativeApiKt", "ExactNativeViewHostKt", "ExactNativeViewWireKt",
        "NativeViewGeometryKt", "NativeViewBackdropKt", "NativeViewSpec", "SharedNativeModuleState", "NativeViewProjection",
        "ParsedNativeViewTail", "NativeAffine2D", "NativeContainerAxMode", "BackdropClipOutScratch", "SceneOverflowIndex",
        "OcclusionSyncCache", "OcclusionSyncCacheKt", "ExactNativeViewHost$Binding", "ExactModule$Companion", "ExactTicket$1",
        "ExactModuleX", "ExactNativeViewHostX", "NativeViewSpecs", "ExactNativeEventsKt", "app/ExactModule", "ExactModuleEntry$Kind",
    ];
    const OTHER_CLASSES: [&str; 10] = [
        "Lexact/android/IbexNative;", "Lexact/android/DynamicPaletteNative;", "Lexact/android/ExactDynamicPalette;",
        "Lexact/android/LocalCalls;", "Lexact/android/app/GeneratedLocalCalls;", "Ldev/exact/shell/ExactWorldSurface;",
        "Ldev/exact/shell/ExactWorldGlyphs;", "Lexact/android/LocalCallsX;", "Lexact/android/IbexNative$1;", "Lexact/android/Other;",
    ];

    fn pick_lines(rng: &mut Rng, pool: &[&str], max: usize) -> String {
        let mut out = String::new();
        for _ in 0..rng.below(max + 1) {
            out.push_str(pool[rng.below(pool.len())]);
            out.push('\n');
        }
        out
    }

    fn post(rng: &mut Rng, plan_ibc: bool) -> Post {
        let mut exports = String::from("Java_exact_android_Native_sessionCreate T 00001000 00000010\n");
        let ibex = ["Java_exact_android_IbexNative_createWithKeptAndIbc T 00001100 00000010", "Java_exact_android_IbexNative_createInAppWithIbc T 00001200 00000010", "Java_exact_android_IbexNative_other T 1 2"];
        if plan_ibc {
            exports.push_str(&pick_lines(rng, &ibex, 3));
        } else if rng.chance(20) {
            exports.push_str(ibex[rng.below(3)]);
            exports.push('\n');
        }
        exports.push_str(&pick_lines(rng, &["Java_exact_android_Native_createInApp T 00001080 00000010", "", "   ", "Java_exact_android_IbexNativeX T 1 2"], 2));
        let dyn_pool = [
            "0000000000001000 T Java_exact_android_Native_sessionCreate",
            "0000000000001100 T Java_exact_android_DynamicPaletteNative_setDynamicPalette",
            "0000000000001100 W Java_exact_android_DynamicPaletteNative_setDynamicPalette",
            "0000000000001100 t Java_exact_android_DynamicPaletteNative_setDynamicPalette",
            "0000000000001100 T Java_exact_android_DynamicPaletteNative_other",
            "0000000000001100 T Java_exact_android_ExactNativeViewHost_nativeCapability",
            "0000000000001100 t Java_exact_android_ExactNativeViewHost_nativeCapability",
            "0000000000001100 T Java_exact_android_ExactNativeViewHost_bind",
            "0000000000001200 T Java_exact_android_LocalCalls_take",
            "0000000000001200 W Java_exact_android_LocalCalls_complete",
            "0000000000001200 T Java_exact_android_LocalCalls_sample",
            "0000000000001200 t Java_exact_android_LocalCalls_take",
            "                 U Java_exact_android_LocalCalls_sample",
            "zz00 T Java_exact_android_LocalCalls_take",
            "0000 TT Java_exact_android_LocalCalls_complete",
            "0000 T Java_exact_android_LocalCalls_sample extra",
            "0000 _ name",
            "",
        ];
        // Palette lines (indices 1..=4) are rarer, so later checks are reached.
        let dynsym = if rng.chance(30) {
            None
        } else {
            let mut text = pick_lines(rng, &dyn_pool[5..], 6);
            if rng.chance(15) {
                text.push_str(dyn_pool[1 + rng.below(4)]);
                text.push('\n');
            }
            text.push_str(dyn_pool[0]);
            text.push('\n');
            Some(text)
        };
        let mut symbols = String::from("0000000000001000 T Java_exact_android_Native_sessionCreate\n");
        if rng.chance(25) {
            symbols.push_str(&pick_lines(rng, &["0000000000002000 t exact_android::native_views::encode", "0000000000002000 t exact_android::native_views::encode", "0000000000001100 T Java_exact_android_DynamicPaletteNative_setDynamicPalette", "0000000000002000 t exact_game_core::development::x"], 1));
        }
        let lib = |name: &str| format!(" 0x0000000000000001 (NEEDED) Shared library: [{name}]");
        let needed_pool = [lib("libc.so"), lib("libm.so"), lib("libvulkan.so"), lib("libfoo.so"), lib("libc.so]"), " (NEEDED) libc.so".into(), "Shared library: [libz.so]".into(), lib("libandroid.so") + "\r"];
        let needed_refs: Vec<&str> = needed_pool.iter().map(String::as_str).collect();
        let needed = if rng.chance(60) { format!("{}\n{}\n", lib("libc.so"), lib("libm.so")) } else { pick_lines(rng, &needed_refs, 3) };
        let surface_needed = if rng.chance(60) { format!("{}\n{}\n", lib("libandroid.so"), lib("libc.so")) } else { pick_lines(rng, &needed_refs, 3) };
        let opts = HybridVerifyOptions {
            unstripped_android: if rng.chance(70) { Some("android.so".into()) } else { None },
            expect_dynamic_colours: rng.chance(20),
            expect_native_views: [None, None, Some(true), Some(false)][rng.below(4)],
            ..Default::default()
        };
        Post {
            exports,
            dynsym,
            symbols,
            needed,
            surface_needed,
            shader_err: if rng.chance(5) { Some("shader bundle refused".into()) } else { None },
            inspect_err: if rng.chance(3) { Some("aapt2 failed".into()) } else { None },
            debuggable: rng.chance(3),
            opts,
        }
    }

    fn release(rng: &mut Rng) -> Vec<u8> {
        use exact_module_schema::closure::{ArtifactKind, ArtifactSurfaceSet, SurfaceEntry};
        let mut entries = std::collections::BTreeSet::new();
        for i in 0..rng.below(3) {
            entries.insert(SurfaceEntry {
                package_id: format!("local/p{i}"),
                provider: "p".into(),
                slice: "s".into(),
                symbol_kind: ["operation", "published-value", "stream", "view", "widget"][rng.below(5)].into(),
                view_commands: if rng.chance(50) { vec!["c".into()] } else { vec![] },
                symbol_name: format!("n{i}"),
                target_schema_digest: "d".into(),
            });
        }
        let mut implementations = std::collections::BTreeMap::new();
        for id in ["local/p0", "local/p1", "vendor/x"] {
            if rng.chance(40) {
                implementations.insert(id.to_string(), "h".to_string());
            }
        }
        let release = exact_module_schema::local::Release {
            target: [exact_module_schema::Target::Android, exact_module_schema::Target::Ios][rng.below(2)],
            surface: ArtifactSurfaceSet { artifact_kind: ArtifactKind::MainExecutable, artifact_id: "app".into(), entries, surface_digest: "d".into() },
            grants: Default::default(),
            implementations,
            swift_pins: Default::default(),
            protocol_routes: Default::default(),
        };
        serde_json::to_vec(&release).unwrap()
    }

    fn sized(name: &str, n: usize) -> Item {
        item(name, vec![7u8; n])
    }

    fn base(world: Option<&str>, rng: &mut Rng) -> Vec<Item> {
        let so = elf(PAGE);
        let mut items = vec![
            item("AndroidManifest.xml", b"manifest".to_vec()),
            item("resources.arsc", b"res".to_vec()),
            item("classes.dex", minimal_dex(if world.is_some() { "Ldev/exact/shell/ExactWorldSurface;" } else { "Lexact/android/ExactActivity;" })),
            item("assets/app.plan", minimal_plan_bytes().to_vec()),
            item("lib/arm64-v8a/libexact_android.so", so.clone()),
        ];
        if let Some(w) = world {
            items.push(item("assets/world.name", w.as_bytes().to_vec()));
            items.push(item(&format!("assets/{w}.shaders"), valid_shader_bundle()));
            items.push(item("lib/arm64-v8a/libexact_surface.so", so));
        }
        if rng.chance(30) {
            items.reverse();
        }
        items
    }

    // Fixed cases put one vector on each side of every size and count guard.
    fn fixed(n: usize) -> Option<Case> {
        let mut rng = Rng(1);
        let mib = 1024 * 1024;
        let mut items = base(None, &mut rng);
        let world = None;
        match n {
            0 => items.push(sized("assets/app_assets/a.mp4", 10 * mib)),
            1 => items.push(sized("assets/app_assets/a.mp4", 10 * mib + 1)),
            2 => (0..4).for_each(|i| items.push(sized(&format!("assets/app_assets/v{i}.mp4"), 8 * mib))),
            3 => {
                (0..4).for_each(|i| items.push(sized(&format!("assets/app_assets/v{i}.mp4"), 8 * mib)));
                items.push(sized("assets/app_assets/z.m4v", 1));
            }
            4 => items.push(sized("assets/app_assets/a.ttf", 8 * mib)),
            5 => items.push(sized("assets/app_assets/a.otf", 8 * mib + 1)),
            6 => (0..3).for_each(|i| items.push(sized(&format!("assets/app_assets/f{i}.ttf"), 8 * mib))),
            7 => {
                (0..3).for_each(|i| items.push(sized(&format!("assets/app_assets/f{i}.ttf"), 8 * mib)));
                items.push(sized("assets/app_assets/z.otf", 1));
            }
            // 16 core entries, then 17 (one-byte DEX bodies keep the APK small).
            8 | 9 => {
                let mut k = 2;
                while items.len() < 16 + (n - 8) {
                    items.push(item(&format!("classes{k}.dex"), b"d".to_vec()));
                    k += 1;
                }
            }
            // 512 entries, then 513.
            10 | 11 => {
                let mut k = 0;
                while items.len() < 512 + (n - 10) {
                    items.push(item(&format!("assets/app_assets/i{k}.png"), b"p".to_vec()));
                    k += 1;
                }
            }
            // Sixteen core entries and twelve images, resources and media:
            // only core entries count toward the sixteen.
            15 => {
                let mut k = 2;
                while items.len() < 16 {
                    items.push(item(&format!("classes{k}.dex"), b"d".to_vec()));
                    k += 1;
                }
                for i in 0..4 {
                    items.push(item(&format!("assets/app_assets/{i}.png"), b"p".to_vec()));
                    items.push(item(&format!("res/drawable/r{i}.png"), b"r".to_vec()));
                    items.push(item(&format!("assets/app_assets/{i}.ttf"), b"f".to_vec()));
                }
            }
            12 => items.push(sized("assets/app_assets/e.png", 0)),
            13 => items.push(sized("assets/app_assets/e.mp4", 0)),
            14 => items.push(sized("assets/app_assets/e.ttf", 0)),
            _ => return None,
        }
        Some(Case { apk: zip(&items, true), world, cleartext: false, post: None })
    }

    pub(crate) fn case(n: usize) -> Case {
        if let Some(c) = fixed(n) {
            return c;
        }
        let mut rng = Rng(0x9e37_79b9_7f4a_7c15 ^ (n as u64).wrapping_mul(0x2545_f491_4f6c_dd1d));
        for _ in 0..4 {
            rng.next();
        }
        let world = if rng.chance(45) { Some(WORLDS[rng.below(WORLDS.len())].to_string()) } else { None };
        let cleartext = rng.chance(30);
        let mut items = base(world.as_deref(), &mut rng);
        // After-walk variety on half the cases: classes, plan kind, tools.
        let mut post_walk = None;
        if rng.chance(50) {
            let kind = rng.below(10);
            let mut descriptors = vec![if world.is_some() { "Ldev/exact/shell/ExactWorldSurface;" } else { "Lexact/android/ExactActivity;" }.to_string()];
            for _ in 0..rng.below(4) {
                let d = OTHER_CLASSES[rng.below(OTHER_CLASSES.len())].to_string();
                if !descriptors.contains(&d) {
                    descriptors.push(d);
                }
            }
            if rng.chance(35) {
                descriptors.push(format!("Lexact/android/{};", VIEW_FAMILY[rng.below(VIEW_FAMILY.len())]));
            }
            // A module release, usually with its release class so the
            // checks after native_views::check_release_class are reached.
            let modules = if rng.chance(15) { Some(release(&mut rng)) } else { None };
            if let Some(bytes) = &modules {
                if rng.chance(80) {
                    use sha2::{Digest, Sha256};
                    let mut hash = Sha256::new();
                    hash.update(bytes);
                    hash.update([0]);
                    descriptors.push(format!("Lexact/android/app/ExactModuleRelease_{:x};", hash.finalize()));
                }
            }
            let mut post_case = post(&mut rng, kind == 9);
            if post_case.opts.expect_dynamic_colours && rng.chance(70) {
                descriptors.push("Lexact/android/DynamicPaletteNative;".into());
                post_case.symbols.push_str("0000000000001100 T Java_exact_android_DynamicPaletteNative_setDynamicPalette\n");
                if let Some(d) = post_case.dynsym.as_mut() {
                    d.push_str("0000000000001100 T Java_exact_android_DynamicPaletteNative_setDynamicPalette\n");
                }
            }
            let refs: Vec<&str> = descriptors.iter().map(String::as_str).collect();
            for it in items.iter_mut() {
                if it.name == b"classes.dex" {
                    it.data = multi_class_dex(&refs);
                }
                if it.name == b"assets/app.plan" {
                    if kind == 7 || kind == 8 {
                        it.data = svg_plan().0.clone();
                    } else if kind == 9 {
                        it.data = ibc_plan().0.clone();
                    }
                }
            }
            if (kind == 7 && rng.chance(80)) || (kind != 7 && rng.chance(5)) {
                let mut v = svg_plan().1.clone();
                if rng.chance(20) {
                    let j = rng.below(v.len());
                    v[j] ^= 1;
                }
                items.push(item("assets/vectors.bin", v));
            }
            if (kind == 9 && rng.chance(80)) || (kind != 9 && rng.chance(5)) {
                items.push(item("assets/app.ibc", ibc_plan().1.clone()));
            }
            if let Some(bytes) = modules {
                items.push(item("assets/ExactModules.json", bytes));
            }
            post_walk = Some(post_case);
        }
        for _ in 0..rng.below(6) {
            let it = extra(&mut rng, world.as_deref());
            let at = rng.below(items.len() + 1);
            items.insert(at, it);
        }
        if rng.chance(15) && !items.is_empty() {
            items.remove(rng.below(items.len()));
        }
        if rng.chance(8) {
            let k = rng.below(items.len());
            let dup = Item { name: items[k].name.clone(), data: items[k].data.clone(), method: items[k].method, flags: 0, ulen: None };
            items.push(dup);
        }
        for _ in 0..[0, 0, 1, 1, 2][rng.below(5)] {
            mutate(&mut rng, &mut items);
        }
        let mut apk = zip(&items, !rng.chance(5));
        if rng.chance(6) {
            let j = rng.below(apk.len());
            apk[j] ^= 1 << rng.below(8);
        }
        if rng.chance(3) {
            apk.truncate(rng.below(apk.len()));
        }
        Case { apk, world, cleartext, post: post_walk }
    }

    #[test]
    fn generated_hybrid_cases() {
        let Ok(path) = std::env::var("AT_HYBRID_OUT") else { return };
        let count: usize = std::env::var("AT_HYBRID_CASES").unwrap().parse().unwrap();
        let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
        std::panic::set_hook(Box::new(|_| {}));
        let mut vec = std::env::var("AT_HYBRID_VEC").ok().map(|p| std::io::BufWriter::new(std::fs::File::create(p).unwrap()));
        let mut shapes = std::collections::HashMap::<String, u32>::new();
        for n in 0..count {
            let c = case(n);
            let package = if c.world.is_some() { "org.exact3.plant_life" } else { "com.exact.hello" };
            let mut opts = HybridVerifyOptions { unstripped_android: Some("android.so".into()), ..Default::default() };
            let exp = HybridExpectation {
                package: package.into(),
                world: c.world.clone(),
                min_sdk: if c.world.is_some() { 33 } else { 29 },
                allow_cleartext: c.cleartext,
            };
            let mut tools = MockTools::new(package, exp.min_sdk, c.cleartext, c.post.as_ref().is_some_and(|p| p.debuggable));
            if let Some(p) = &c.post {
                tools.android_exports = p.exports.clone();
                tools.android_dynamic_symbols = p.dynsym.clone();
                tools.android_symbols = p.symbols.clone();
                tools.android_needed = p.needed.clone();
                tools.surface_needed = p.surface_needed.clone();
                tools.shader_err = p.shader_err.clone();
                tools.inspect_err = p.inspect_err.clone();
                opts = p.opts.clone();
            }
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| verify_hybrid_with(&c.apk, &opts, &exp, &tools)));
            let result_copy = match &result {
                Ok(r) => Some(r.clone()),
                Err(_) => None,
            };
            let text = match result {
                Ok(Ok(sizes)) => format!("ok {sizes:?}"),
                Ok(Err(e)) => format!("err {e:?}"),
                Err(_) => "panic".to_string(),
            };
            writeln!(out, "{n} {text}").unwrap();
            if let Some(v) = vec.as_mut() {
                // The first small case of each outcome shape among the first 200,000
                // (twelve for an accepted shape), and every small fixed case, becomes a K vector.
                // Every run of at least that many writes the same file. Only cases
                // with the default tools count: their Stage 1 passes, so Rust walked them.
                let shape: String = match &result_copy {
                    // An accepted case's shape is which sizes are nonzero.
                    Some(Ok(s)) => [s.android_library, s.surface_library, s.dex, s.resources, s.plan, s.shaders, s.zip_overhead]
                        .iter().map(|&v| if v == 0 { '0' } else { 'N' }).collect::<String>() + &format!(" {}", c.world.is_some()),
                    _ => text.chars().map(|c| if c.is_ascii_digit() { 'N' } else { c }).take(72).collect(),
                };
                let seen = shapes.entry(shape).or_insert(0);
                if n < 200_000 && c.post.is_none() && c.apk.len() <= 4000 && (n < 16 || *seen < if matches!(result_copy, Some(Ok(_))) { 12 } else { 1 }) {
                    *seen += 1;
                    let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
                    let dir = match crate::verify::directory_in_range(&c.apk, 4, 512) {
                        Some((end, start, count)) => format!("{start} {end} {count}"),
                        None => "- - -".into(),
                    };
                    let answer = match &result_copy {
                        Some(Ok(s)) => format!("ok {} {} {} {} {} {} {} {} {}", s.apk, s.android_library, s.surface_library, s.dex, s.resources, s.plan, s.shaders, s.signature, s.zip_overhead),
                        Some(Err(e)) => format!("err {}", hex(e.as_bytes())),
                        None => "panic".into(),
                    };
                    writeln!(v, "{n} {} {} {} {dir} {answer}", hex(&c.apk), c.world.as_deref().map_or("-".into(), |w| hex(w.as_bytes())), c.cleartext as u8).unwrap();
                }
            }
        }
    }
}
