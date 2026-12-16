//! Per-method dispatch verification for the `exact_game_asset` K facade.
//! Checks that calling each public facade method increments its own K symbol
//! counter via `ga_hits_for` (closing shared-symbol Rust-fallback gaps).

use exact_game_asset::{
    self as asset,
    animation::{
        self, AnimatedModel, Animation, AnimationClip, Binding, Curve, CurveKey, Joint, Motion,
        OwnedAnimatedModel, RigNode, Weights,
    },
    animation as animation_write,
    bundle::{AssetBundle, AssetFamily},
    catalogue::{self, Catalogue, Cells, Entry, Place},
    resolve, Arrival, Shelf,
    model::{self, Material, ModelRecord, Node, Part, NONE},
    model_picture::{self, Encoding, EncodingSet, Mips},
    record::{self, Cut, ReadSeed, Rect, Sampling},
    skeleton::{self, Matrix},
    Fact, Facts, Kind, Model, Picture, Rectangle, Refused, Sound, Texture,
};
use exact_game_core::{
    data::{self as d, Hasher, Named, Reader, SavedField},
    math::{Pose, Quat, Vec3},
    Registration, RollKey,
};
use exact_gpu_device::Capabilities;
use std::hint::black_box;

extern "C" {
    fn ga_hits_for(name: *const u8) -> u64;
    fn ga_poison_set(name: *const u8);
}

fn hits(sym: &[u8]) -> u64 {
    assert_eq!(sym.last().copied(), Some(0), "symbol must be NUL-terminated");
    unsafe { ga_hits_for(sym.as_ptr()) }
}

// R9 per entry. GA_TRACE prints each call's index, label and the hash of
// what it returned. GA_POISON=n runs call n with its K symbol's outputs
// changed (every word of each written slice and the return value, see
// oracle/hits.py), prints the same line for it and exits: oracle/poison.py
// requires each line to differ from the unchanged run's, so an entry that
// enters K but answers from Rust is refused.
fn expect_k<R: std::fmt::Debug>(label: &str, sym: &[u8], count: &mut usize, action: impl FnOnce() -> R) -> R {
    expect_k_show(label, sym, count, action, |r| format!("{r:?}"))
}

fn trace(kind: &str, index: usize, label: &str, shown: &str) {
    let mut h = Hasher::new();
    h.bytes(shown.as_bytes());
    println!("{kind}\t{index}\t{label}\t{:016x}", h.finish());
}

fn expect_k_show<R>(label: &str, sym: &[u8], count: &mut usize, action: impl FnOnce() -> R, show: impl Fn(&R) -> String) -> R {
    let poison = std::env::var("GA_POISON").ok().map(|v| v.parse::<usize>().unwrap());
    if poison == Some(*count) {
        unsafe { ga_poison_set(sym.as_ptr()) };
        let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(action));
        unsafe { ga_poison_set(std::ptr::null()) };
        let shown = out.as_ref().map_or_else(|_| "panic".to_string(), |r| show(r));
        trace("poisoned", *count, label, &shown);
        std::process::exit(0);
    }
    let before = hits(sym);
    let out = action();
    let after = hits(sym);
    if std::env::var_os("GA_TRACE").is_some() {
        trace("call", *count, label, &show(&out));
    }
    assert!(
        after > before,
        "dispatch failure: {label} did not enter K symbol {:?} (before={before}, after={after})",
        std::str::from_utf8(&sym[..sym.len() - 1]).unwrap()
    );
    *count += 1;
    out
}

fn arrival_show(a: &Arrival) -> String {
    format!("{} {} {:?} {:?} {}", a.visits, a.rows, a.missing(), a.wanted().collect::<Vec<_>>(), a.is_complete())
}

fn about_show(a: &d::About, depth: u32) -> String {
    if depth == 0 {
        return "..".into();
    }
    match a {
        d::About::Plain => "plain".into(),
        d::About::Hint(f, _) => format!("hint({})", about_show(&f(), depth - 1)),
        d::About::Capped(n, f) => format!("capped {n}({})", about_show(&f(), depth - 1)),
        d::About::Items(f) => format!("items({})", about_show(&f(), depth - 1)),
        d::About::Record(n, f) => format!("record {n} {:?} {}", f.form, f.fields.len()),
        d::About::Enum(n, v) => format!("enum {n} {:?}", v.iter().map(|f| f.fields.len()).collect::<Vec<_>>()),
    }
}

fn hash_bytes(bytes: &[u8]) -> u64 {
    let mut hasher = Hasher::new();
    hasher.bytes(bytes);
    hasher.finish()
}

fn check_data<T: SavedField + Named + std::fmt::Debug>(label: &str, value: T, count: &mut usize) {
    // Call about() before shape() so the OnceLock table initializes through ga_about/ga_field.
    let _ = expect_k_show(&format!("{label}::about"), b"ga_about\0", count, || T::about(), |a| about_show(a, 4));
    let _ = expect_k(&format!("{label}::shape"), b"ga_shape\0", count, || T::shape());
    let encoded = expect_k(&format!("{label}::encode"), b"ga_data\0", count, || {
        d::encode(&value)
    });
    let _ = expect_k(&format!("{label}::decode"), b"ga_decode\0", count, || {
        let mut reader = Reader::new(&encoded);
        T::decode(&mut reader).unwrap()
    });
    let _ = expect_k(&format!("{label}::skip"), b"ga_skip\0", count, || {
        let mut reader = Reader::new(&encoded);
        T::skip(&mut reader).unwrap()
    });
}

fn load_indexed_fixture() -> Vec<u8> {
    include_str!(concat!(
        env!("RUST_TREE"),
        "/game/clips/tests/fixtures/indexed.hex"
    ))
    .split_whitespace()
    .flat_map(|token| {
        (0..token.len())
            .step_by(2)
            .map(move |idx| u8::from_str_radix(&token[idx..idx + 2], 16).unwrap())
    })
    .collect()
}

fn main() {
    let mut count: usize = 0;

    // 1. data.rs (Data impls on all 6 saved types)
    let path = black_box("tiles/world.png");
    let rect_path = black_box("tiles/world.png#oak");
    let sample_fact = Fact {
        handle: 4321,
        asked: 7,
        width: 16,
        height: 32,
        frames: 4,
        ticks: 12,
    };
    check_data("Picture", Picture(11), &mut count);
    check_data("Sound", Sound(22), &mut count);
    check_data("Model", Model(33), &mut count);
    check_data(
        "Rectangle",
        Rectangle {
            picture: Picture(11),
            key: 44,
        },
        &mut count,
    );
    check_data("Fact", sample_fact, &mut count);
    check_data("Facts", Facts::new(vec![sample_fact]), &mut count);

    // 2. lib.rs
    let pic_handle = expect_k("Picture::named", b"ga_named\0", &mut count, || {
        Picture::named(path)
    });
    let snd_handle = expect_k("Sound::named", b"ga_named\0", &mut count, || {
        Sound::named(path)
    });
    let _ = expect_k("Texture::named", b"ga_named\0", &mut count, || {
        Texture::named(path)
    });
    let mdl_handle = expect_k("Model::named", b"ga_named\0", &mut count, || {
        Model::named(path)
    });
    let _ = expect_k("Picture::words", b"ga_words\0", &mut count, || {
        RollKey::words(&pic_handle)
    });
    let _ = expect_k("Sound::words", b"ga_words\0", &mut count, || {
        RollKey::words(&snd_handle)
    });
    let _ = expect_k("Model::words", b"ga_words\0", &mut count, || {
        RollKey::words(&mdl_handle)
    });
    let rect_handle = expect_k("Rectangle::named", b"ga_rectangle\0", &mut count, || {
        Rectangle::named(rect_path)
    });
    let _ = expect_k("Rectangle::frame", b"ga_frame\0", &mut count, || {
        black_box(rect_handle).frame()
    });
    let _ = expect_k("asset::key", b"ga_key\0", &mut count, || {
        asset::key(black_box(0x1234_5678_9abc_def0))
    });
    let _ = expect_k_show("asset::list", b"ga_list\0", &mut count, || asset::list(), |l| format!("{} {:?}", l.name, l.path));
    let reg = expect_k_show("asset::register", b"ga_registration\0", &mut count, || {
        asset::register(Registration::new())
    }, |r| format!("{} {:?} {:?}", r.tick_rate(), r.supplied_ids().collect::<Vec<_>>(), r.lists().iter().map(|l| l.name).collect::<Vec<_>>()));

    // 3. record.rs
    let pixels = [
        10u8, 20, 30, 255, 40, 50, 60, 255, 70, 80, 90, 255, 100, 110, 120, 255,
    ];
    let pic_wire = expect_k("record::write_picture", b"ga_write_picture\0", &mut count, || {
        record::write_picture(
            [2, 2],
            Sampling::Nearest,
            0,
            Cut::Grid { cols: 1, rows: 1 },
            &pixels,
        )
    });
    let pic = expect_k("record::picture", b"ga_picture\0", &mut count, || {
        record::picture(&pic_wire).unwrap()
    });
    let _ = expect_k(
        "record::picture_seeded",
        b"ga_picture\0",
        &mut count,
        || record::picture_seeded(&pic_wire, ReadSeed::WrappingSize).unwrap(),
    );
    let _ = expect_k("PictureRecord::frames", b"ga_picture_frames\0", &mut count, || {
        pic.frames()
    });
    let _ = expect_k("PictureRecord::rect", b"ga_picture_rect\0", &mut count, || {
        pic.rect(0)
    });
    let _ = expect_k("PictureRecord::named", b"ga_picture_rect\0", &mut count, || {
        pic.named(1)
    });
    let pixel_len = expect_k(
        "PictureRecord::pixel_bytes",
        b"ga_pixel_bytes\0",
        &mut count,
        || pic.pixel_bytes(),
    );
    let mut full_pixels = vec![0u8; pixel_len];
    expect_k(
        "PictureRecord::pixels_into",
        b"ga_pixels\0",
        &mut count,
        || pic.pixels_into(&mut full_pixels).unwrap(),
    );
    let mut one_row = vec![0u8; 8];
    expect_k("PictureRecord::row_into", b"ga_pixels\0", &mut count, || {
        pic.row_into(0, None, &mut one_row).unwrap()
    });
    let _ = expect_k("record::palette", b"ga_palette\0", &mut count, || {
        record::palette(&pixels)
    });

    let pcm_samples = [100i16, -200, 300, -400];
    let snd_wire = expect_k("record::write_sound", b"ga_write_sound\0", &mut count, || {
        record::write_sound(48000, 1, &pcm_samples)
    });
    let _ = expect_k(
        "record::write_packed_sound",
        b"ga_write_sound\0",
        &mut count,
        || record::write_packed_sound(48000, 1, &pcm_samples),
    );
    let snd = expect_k("record::sound", b"ga_sound\0", &mut count, || {
        record::sound(&snd_wire).unwrap()
    });
    let _ = expect_k("record::sound_seeded", b"ga_sound\0", &mut count, || {
        record::sound_seeded(&snd_wire, ReadSeed::LengthUnchecked).unwrap()
    });
    let snd_len = expect_k("SoundRecord::len", b"ga_samples\0", &mut count, || {
        snd.len()
    });
    let _ = expect_k(
        "SoundRecord::is_empty",
        b"ga_sound_empty\0",
        &mut count,
        || snd.is_empty(),
    );
    let _ = expect_k("SoundRecord::frames", b"ga_samples\0", &mut count, || {
        snd.frames()
    });
    let mut out_samples = vec![0i16; snd_len];
    expect_k("SoundRecord::samples_into", b"ga_pcm\0", &mut count, || {
        snd.samples_into(&mut out_samples).unwrap()
    });
    let _ = expect_k("Refused::code", b"ga_code\0", &mut count, || {
        black_box(Refused::Short).code()
    });
    let _ = expect_k("Refused::fix", b"ga_fix\0", &mut count, || {
        black_box(Refused::Short).fix()
    });

    // 4. catalogue.rs
    let pic_digest = hash_bytes(&pic_wire);
    let pic_entry = Entry {
        handle: pic_handle.0,
        digest: pic_digest,
        group: asset::START,
        bytes: pic_wire.len() as u32,
        kind: Kind::Picture,
        place: Place::Nearest,
        sampling: Sampling::Nearest,
        border: 0,
        layer: 0,
        origin: [0, 0],
        size: [2, 2],
        cells: Cells::Grid([1, 1]),
        keepers: 0,
    };
    let named_rect = Rect {
        name: 0xdead_beef,
        x: 0,
        y: 0,
        w: 2,
        h: 2,
        pivot: [0, 0],
    };
    let rect_entry = Entry {
        handle: pic_handle.0.wrapping_add(1),
        digest: pic_digest,
        group: asset::START,
        bytes: pic_wire.len() as u32,
        kind: Kind::Picture,
        place: Place::Nearest,
        sampling: Sampling::Nearest,
        border: 0,
        layer: 0,
        origin: [0, 0],
        size: [2, 2],
        cells: Cells::Rects { first: 0, count: 1 },
        keepers: 0,
    };
    let mut cat_entries = vec![pic_entry, rect_entry];
    cat_entries.sort_by_key(|entry| entry.handle);
    let cat_wire = expect_k("catalogue::write", b"ga_write_catalogue\0", &mut count, || {
        catalogue::write(256, [1, 1], &cat_entries, &[named_rect])
    });
    let cat_var_wire = expect_k(
        "catalogue::write_with_variants",
        b"ga_write_catalogue\0",
        &mut count,
        || catalogue::write_with_variants(256, [1, 1], &cat_entries, &[named_rect], &[]),
    );
    let cat = expect_k("Catalogue::read", b"ga_catalogue\0", &mut count, || {
        Catalogue::read(&cat_wire).unwrap()
    });
    let _ = expect_k(
        "Catalogue::read_seeded",
        b"ga_catalogue\0",
        &mut count,
        || Catalogue::read_seeded(&cat_wire, ReadSeed::LinearScan).unwrap(),
    );
    let _ = expect_k("Catalogue::len", b"ga_entry_count\0", &mut count, || {
        cat.len()
    });
    let _ = expect_k(
        "Catalogue::is_empty",
        b"ga_catalogue_empty\0",
        &mut count,
        || cat.is_empty(),
    );
    let _ = expect_k("Catalogue::entry", b"ga_entry\0", &mut count, || {
        cat.entry(0).unwrap()
    });
    let _ = expect_k("Catalogue::find", b"ga_search\0", &mut count, || {
        cat.find(pic_entry.handle).unwrap()
    });
    let mut search_cost = 0u64;
    let _ = expect_k(
        "Catalogue::find_counted",
        b"ga_search\0",
        &mut count,
        || cat.find_counted(pic_entry.handle, &mut search_cost).unwrap(),
    );
    let _ = expect_k("Catalogue::rect", b"ga_rect\0", &mut count, || {
        cat.rect(&pic_entry, 0).unwrap()
    });
    let _ = expect_k("Catalogue::named", b"ga_rect\0", &mut count, || {
        cat.named(&rect_entry, named_rect.name).unwrap()
    });
    let _ = expect_k("Catalogue::frame", b"ga_rect\0", &mut count, || {
        cat.frame(&pic_entry, 0).unwrap()
    });
    let _ = expect_k(
        "Catalogue::select_encoding",
        b"ga_variants\0",
        &mut count,
        || Catalogue::select_encoding(&cat_var_wire, EncodingSet::RGBA8).unwrap(),
    );
    let _ = expect_k("catalogue::digests", b"ga_variants\0", &mut count, || {
        catalogue::digests(&cat_var_wire).unwrap()
    });

    // 5. model_picture.rs
    let _ = expect_k("Encoding::from_byte", b"ga_encoding\0", &mut count, || {
        Encoding::from_byte(black_box(0)).unwrap()
    });
    let _ = expect_k("Encoding::bit", b"ga_bit\0", &mut count, || {
        black_box(Encoding::Bc7).bit()
    });
    let _ = expect_k("Encoding::block_size", b"ga_block\0", &mut count, || {
        black_box(Encoding::Bc7).block_size()
    });
    let _ = expect_k("Encoding::bytes_per_block", b"ga_unit\0", &mut count, || {
        black_box(Encoding::Bc7).bytes_per_block()
    });
    let _ = expect_k(
        "Encoding::level_bytes",
        b"ga_level_bytes\0",
        &mut count,
        || black_box(Encoding::Bc7).level_bytes(black_box(256)),
    );
    let rgba_chain_len = expect_k(
        "Encoding::chain_bytes",
        b"ga_chain_bytes\0",
        &mut count,
        || black_box(Encoding::Rgba8).chain_bytes(black_box(256)),
    );
    let bc7_set = expect_k("EncodingSet::of", b"ga_bit\0", &mut count, || {
        EncodingSet::of(black_box(Encoding::Bc7))
    });
    let combined = expect_k("EncodingSet::union", b"ga_union\0", &mut count, || {
        black_box(EncodingSet::RGBA8).union(black_box(bc7_set))
    });
    let _ = expect_k("EncodingSet::with", b"ga_union\0", &mut count, || {
        black_box(EncodingSet::RGBA8).with(black_box(Encoding::Astc4x4))
    });
    let _ = expect_k("EncodingSet::contains", b"ga_contains\0", &mut count, || {
        black_box(combined).contains(black_box(Encoding::Bc7))
    });
    let _ = expect_k("EncodingSet::bits", b"ga_bits\0", &mut count, || {
        black_box(combined).bits()
    });
    let rgba_mips_buf = vec![0x80u8; rgba_chain_len];
    let mips_wire = expect_k("model_picture::write", b"ga_write_mips\0", &mut count, || {
        model_picture::write(256, true, &rgba_mips_buf).unwrap()
    });
    let bc7_mips_buf = vec![0u8; Encoding::Bc7.chain_bytes(256)];
    let _ = expect_k(
        "model_picture::write_encoded",
        b"ga_write_mips\0",
        &mut count,
        || model_picture::write_encoded(256, true, Encoding::Bc7, &bc7_mips_buf).unwrap(),
    );
    let mips = expect_k_show("Mips::read", b"ga_mips\0", &mut count, || {
        Mips::read(&mips_wire).unwrap()
    }, |m| format!("{:?}", (0..m.levels() + 1).map(|i| m.level(i).map(|(s, b)| (s, b.len()))).collect::<Vec<_>>()));
    let _ = expect_k("Mips::levels", b"ga_levels\0", &mut count, || mips.levels());
    let _ = expect_k("Mips::level", b"ga_level\0", &mut count, || {
        mips.level(0).unwrap()
    });

    // 6. model.rs
    // Rebuild the indexed fixture's rigid geometry through the writer.
    let fixture = load_indexed_fixture();
    let g = AnimatedModel::read(&fixture).unwrap().geometry;
    let c = g.counts();
    let indices: Vec<u32> = g.indices().chunks_exact(4).map(|w| u32::from_le_bytes(w.try_into().unwrap())).collect();
    let parts: Vec<Part> = (0..c[2]).map(|i| g.part(i).unwrap()).collect();
    let materials: Vec<Material> = (0..c[3]).map(|i| g.material(i).unwrap()).collect();
    let nodes: Vec<Node> = (0..c[4]).map(|i| g.node(i).unwrap()).collect();
    let pictures: Vec<u64> = (0..c[5]).map(|i| g.picture(i).unwrap()).collect();
    let vertex_bytes = g.vertices().to_vec();
    let model_wire = expect_k("model::write", b"ga_write_model\0", &mut count, || {
        model::write(
            &vertex_bytes,
            &indices,
            &parts,
            &materials,
            &nodes,
            &pictures,
        )
        .unwrap()
    });
    let model_rec = expect_k("ModelRecord::read", b"ga_model\0", &mut count, || {
        ModelRecord::read(&model_wire).unwrap()
    });
    let _ = expect_k("ModelRecord::vertices", b"ga_stream\0", &mut count, || {
        model_rec.vertices()
    });
    let _ = expect_k("ModelRecord::indices", b"ga_stream\0", &mut count, || {
        model_rec.indices()
    });
    let _ = expect_k("ModelRecord::counts", b"ga_count\0", &mut count, || {
        model_rec.counts()
    });
    let _ = expect_k("ModelRecord::part", b"ga_row_words\0", &mut count, || {
        model_rec.part(0).unwrap()
    });
    let _ = expect_k(
        "ModelRecord::material",
        b"ga_row_words\0",
        &mut count,
        || model_rec.material(0).unwrap(),
    );
    let _ = expect_k("ModelRecord::node", b"ga_row_words\0", &mut count, || {
        model_rec.node(0).unwrap()
    });
    let _ = expect_k(
        "ModelRecord::picture",
        b"ga_row_words\0",
        &mut count,
        || model_rec.picture(0),
    );

    // 7. animation.rs
    let anim_bytes = load_indexed_fixture();
    let anim = expect_k("AnimatedModel::read", b"ga_animation\0", &mut count, || {
        AnimatedModel::read(&anim_bytes).unwrap()
    });
    let node_total = expect_k(
        "AnimatedModel::node_count",
        b"ga_count\0",
        &mut count,
        || anim.node_count(),
    );
    let joint_total = expect_k(
        "AnimatedModel::joint_count",
        b"ga_count\0",
        &mut count,
        || anim.joint_count(),
    );
    let _ = expect_k(
        "AnimatedModel::clip_count",
        b"ga_count\0",
        &mut count,
        || anim.clip_count(),
    );
    let _ = expect_k("AnimatedModel::node", b"ga_row_words\0", &mut count, || {
        anim.node(0).unwrap()
    });
    let _ = expect_k(
        "AnimatedModel::rest_pose",
        b"ga_row_words\0",
        &mut count,
        || anim.rest_pose(0).unwrap(),
    );
    let _ = expect_k("AnimatedModel::parent", b"ga_row_words\0", &mut count, || {
        anim.parent(0).unwrap()
    });
    let _ = expect_k("AnimatedModel::joint", b"ga_row_words\0", &mut count, || {
        anim.joint(0).unwrap()
    });
    let _ = expect_k(
        "AnimatedModel::binding",
        b"ga_row_words\0",
        &mut count,
        || anim.binding(0).unwrap(),
    );
    let _ = expect_k(
        "AnimatedModel::weights",
        b"ga_row_words\0",
        &mut count,
        || anim.weights(0),
    );
    let clip: AnimationClip<'_> =
        expect_k("AnimatedModel::clip", b"ga_clip_stride\0", &mut count, || {
            anim.clip(0).unwrap()
        });
    let _ = expect_k(
        "AnimationClip::node_count",
        b"ga_count\0",
        &mut count,
        || clip.node_count(),
    );
    let curve: Curve<'_> = expect_k("AnimationClip::curve", b"ga_curve\0", &mut count, || {
        clip.curve(0, 0).unwrap()
    });
    let _ = expect_k("Curve::len", b"ga_count\0", &mut count, || curve.len());
    let _ = expect_k("Curve::is_empty", b"ga_curve_empty\0", &mut count, || {
        curve.is_empty()
    });
    let _ = expect_k("Curve::key", b"ga_row_words\0", &mut count, || {
        curve.key(0).unwrap()
    });
    let _ = expect_k("animation::clip_id", b"ga_hash\0", &mut count, || {
        animation::clip_id("walk")
    });

    // 8. animation_owner.rs
    let owned = expect_k(
        "OwnedAnimatedModel::read",
        b"ga_owner_open\0",
        &mut count,
        || OwnedAnimatedModel::read(anim_bytes.clone()).unwrap(),
    );
    let _ = expect_k(
        "OwnedAnimatedModel::bytes",
        b"ga_owner_bytes\0",
        &mut count,
        || owned.bytes(),
    );
    let _ = expect_k(
        "OwnedAnimatedModel::view",
        b"ga_owner_loans\0",
        &mut count,
        || {
            let view = owned.view();
            view.node_count()
        },
    );
    expect_k(
        "OwnedAnimatedModel::drop",
        b"ga_owner_release\0",
        &mut count,
        || drop(owned),
    );

    // 9. animation_write.rs
    let rig_nodes = [RigNode {
        parent: NONE,
        source: 0,
        name: "root",
        rest: Pose {
            translation: Vec3::new(0.0, 0.0, 0.0),
            rotation: Quat {
                x: 0.0,
                y: 0.0,
                z: 0.0,
                w: 1.0,
            },
            scale: Vec3::new(1.0, 1.0, 1.0),
        },
    }];
    let rig_joints = [Joint {
        node: 0,
        parent: NONE,
        inverse_bind: Matrix::IDENTITY,
    }];
    let rig_bindings = [Binding {
        node: 0,
        weights: 1,
    }];
    let rig_weights = [
        Weights {
            joints: [0, 0, 0, 0],
            weights: [1.0, 0.0, 0.0, 0.0],
        };
        3
    ];
    let rig_curves = [
        vec![CurveKey {
            tick: 0,
            interpolation: 0,
            value: [0.0, 0.0, 0.0, 0.0],
            out: [0.0; 4],
            into: [0.0; 4],
        }],
        vec![CurveKey {
            tick: 0,
            interpolation: 0,
            value: [0.0, 0.0, 0.0, 1.0],
            out: [0.0; 4],
            into: [0.0; 4],
        }],
        vec![CurveKey {
            tick: 0,
            interpolation: 0,
            value: [1.0, 1.0, 1.0, 0.0],
            out: [0.0; 4],
            into: [0.0; 4],
        }],
    ];
    let rig_clips = [Animation {
        name: "idle",
        length: 1,
        curves: &rig_curves,
    }];
    let _ = expect_k(
        "animation_write::write",
        b"ga_write_animation\0",
        &mut count,
        || {
            animation_write::write(
                &model_wire,
                Motion {
                    nodes: &rig_nodes,
                    joints: &rig_joints,
                    clips: &rig_clips,
                    bindings: &rig_bindings,
                    weights: &rig_weights,
                },
            )
            .map(|v| hash_bytes(&v))
        },
    );

    // 10. skeleton.rs
    let unit_pose = Pose {
        translation: Vec3::new(1.0, 2.0, 3.0),
        rotation: Quat {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        },
        scale: Vec3::new(1.0, 1.0, 1.0),
    };
    let mat = expect_k("Matrix::of", b"ga_matrix\0", &mut count, || {
        Matrix::of(unit_pose)
    });
    let _ = expect_k("Matrix::point", b"ga_point\0", &mut count, || {
        mat.point(Vec3::new(1.0, -2.0, 3.0))
    });
    let _ = expect_k("Matrix::times", b"ga_times\0", &mut count, || {
        mat.times(Matrix::IDENTITY)
    });
    let poses: Vec<Pose> = (0..node_total)
        .map(|idx| anim.rest_pose(idx).unwrap())
        .collect();
    let mut worlds = vec![Matrix::IDENTITY; node_total as usize];
    let mut palette_mats = vec![Matrix::IDENTITY; joint_total as usize];
    expect_k("skeleton::compose", b"ga_compose\0", &mut count, || {
        skeleton::compose(anim, &poses, &mut worlds, &mut palette_mats).unwrap()
    });

    // 11. bundle.rs
    let bundle = AssetBundle {
        families: vec![AssetFamily {
            encoding: Encoding::Rgba8,
            catalogue: cat_wire.clone(),
        }],
        records: vec![(pic_digest, pic_wire.clone())],
    };
    let bundle_wire = expect_k(
        "AssetBundle::encode",
        b"ga_encode_bundle\0",
        &mut count,
        || bundle.encode().unwrap(),
    );
    let decoded_bundle = expect_k("AssetBundle::decode", b"ga_bundle\0", &mut count, || {
        AssetBundle::decode(&bundle_wire).unwrap()
    });
    let chosen_family = expect_k("AssetBundle::select", b"ga_select\0", &mut count, || {
        decoded_bundle.select(Capabilities::default()).unwrap()
    });
    let _ = expect_k(
        "AssetBundle::records_for",
        b"ga_records_for\0",
        &mut count,
        || decoded_bundle.records_for(chosen_family).unwrap(),
    );
    let _ = expect_k(
        "AssetBundle::family_metrics",
        b"ga_metrics\0",
        &mut count,
        || decoded_bundle.family_metrics(Encoding::Rgba8).unwrap(),
    );

    // 12. facts.rs
    let built_facts = expect_k("Facts::new", b"ga_facts_sort\0", &mut count, || {
        Facts::new(vec![sample_fact])
    });
    let _ = expect_k("Facts::rows", b"ga_fact_rows\0", &mut count, || {
        built_facts.rows().len()
    });
    let _ = expect_k("Facts::frames", b"ga_probe\0", &mut count, || {
        built_facts.frames(Picture(sample_fact.handle))
    });
    let _ = expect_k("Facts::size", b"ga_probe\0", &mut count, || {
        built_facts.size(Picture(sample_fact.handle))
    });
    let _ = expect_k("Facts::ticks", b"ga_probe\0", &mut count, || {
        built_facts.ticks(Sound(sample_fact.handle))
    });
    let _ = expect_k("facts::resolve", b"ga_resolve\0", &mut count, || {
        resolve(built_facts, &reg).unwrap()
    });

    // 13. arrival.rs and animated_arrival.rs
    let shelf = Shelf::default();
    let _ = expect_k("Shelf::ready", b"ga_ready\0", &mut count, || shelf.ready());
    let _ = expect_k("Shelf::arrays", b"ga_arrays\0", &mut count, || {
        shelf.arrays()
    });
    let _ = expect_k("Shelf::seeded", b"ga_seeded\0", &mut count, || {
        shelf.seeded(ReadSeed::KeepersUnchecked)
    });
    expect_k("Shelf::seed", b"ga_set_seed\0", &mut count, || {
        shelf.seed(ReadSeed::KeepersUnchecked);
        // What the seed changed, read through another symbol.
        [ReadSeed::KeepersUnchecked, ReadSeed::WrittenWhole].map(|s| shelf.seeded(s))
    });
    let own_handle = pic_handle.0.wrapping_add(2);
    let own_entry = Entry {
        handle: own_handle,
        digest: pic_digest,
        group: asset::START,
        bytes: pic_wire.len() as u32,
        kind: Kind::Picture,
        place: Place::Own,
        sampling: Sampling::Nearest,
        border: 0,
        layer: u32::MAX,
        origin: [0, 0],
        size: [2, 2],
        cells: Cells::Grid([1, 1]),
        keepers: 1,
    };
    let mut arrival_entries = vec![pic_entry, own_entry];
    arrival_entries.sort_by_key(|entry| entry.handle);
    let arrival_cat = catalogue::write(256, [1, 1], &arrival_entries, &[]);
    let mut arrival = expect_k_show("Arrival::begin", b"ga_begin\0", &mut count, || {
        Arrival::begin(&shelf, arrival_cat, 4096).unwrap()
    }, arrival_show);
    let _ = expect_k("Shelf::keep", b"ga_keep\0", &mut count, || {
        shelf.keep(own_handle, [2, 2])
    });
    let _ = expect_k("Shelf::kept", b"ga_owners\0", &mut count, || shelf.kept());
    let _ = expect_k("Shelf::owners", b"ga_owners\0", &mut count, || {
        shelf.owners(own_handle)
    });
    let _ = expect_k("Arrival::is_complete", b"ga_complete\0", &mut count, || {
        arrival.is_complete()
    });
    expect_k("Arrival::seed", b"ga_bound\0", &mut count, || {
        arrival.seed(ReadSeed::KeepersUnchecked);
        arrival_show(&arrival)
    });
    expect_k("Arrival::bound", b"ga_bound\0", &mut count, || {
        arrival.bound(4096);
        arrival_show(&arrival)
    });
    let _ = expect_k("Arrival::wanted", b"ga_waiting\0", &mut count, || {
        arrival.wanted().next()
    });
    let _ = expect_k("Arrival::missing", b"ga_waiting\0", &mut count, || {
        arrival.missing()
    });
    expect_k("Arrival::record", b"ga_admit\0", &mut count, || {
        arrival.record(pic_digest, pic_wire.clone()).unwrap()
    });
    expect_k("Arrival::step", b"ga_step\0", &mut count, || {
        let mut done = false;
        while !done {
            done = arrival.step(&mut |_, _, _| {}).unwrap();
        }
    });
    let _ = expect_k("Shelf::entry", b"ga_search\0", &mut count, || {
        shelf.entry(pic_entry.handle).unwrap()
    });
    let _ = expect_k("Shelf::entries", b"ga_entry\0", &mut count, || {
        shelf.entries()
    });
    let _ = expect_k("Shelf::find", b"ga_find\0", &mut count, || {
        shelf.find(pic_entry.handle, 0).unwrap()
    });
    let _ = expect_k("Shelf::placed", b"ga_find\0", &mut count, || {
        shelf.placed(pic_entry.handle, 0).unwrap()
    });

    // Model arrival for Arrival::models, animated_record, take_record, and Drop::drop
    let anim_digest = hash_bytes(&anim_bytes);
    let anim_counts = anim.geometry.counts();
    let model_entry = Entry {
        handle: mdl_handle.0,
        digest: anim_digest,
        group: asset::START,
        bytes: anim_bytes.len() as u32,
        kind: Kind::Model,
        place: Place::Unplaced,
        sampling: Sampling::Nearest,
        border: 0,
        layer: 0,
        origin: [0, 0],
        size: [anim_counts[0], anim_counts[1]],
        cells: Cells::Grid([anim_counts[2], anim_counts[3]]),
        keepers: 0,
    };
    let model_cat = catalogue::write(256, [1, 1], &[model_entry], &[]);
    let model_shelf = Shelf::default();
    let mut model_arrival = expect_k_show("Arrival::models", b"ga_begin\0", &mut count, || {
        Arrival::models(&model_shelf, model_cat, asset::START, 1 << 20).unwrap()
    }, arrival_show);
    expect_k("Arrival::animated_record", b"ga_admit\0", &mut count, || {
        model_arrival
            .animated_record(anim_digest, anim_bytes.clone())
            .unwrap()
    });
    let _ = expect_k("Arrival::take_record", b"ga_take\0", &mut count, || {
        model_arrival.take_record().unwrap()
    });
    expect_k("Arrival::drop", b"ga_cancel\0", &mut count, || {
        drop(model_arrival)
    });

    println!("dispatch_methods={count}");
}
