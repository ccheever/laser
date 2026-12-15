// Only values the original declares const or static are materialized here.
use std::{fmt::Write, fs, path::Path};
include!("source.rs");

fn main() {
    let path = Path::new("overlay/game/3d/src");
    let names = ["SOLID_PART", "STAND_PART", "LAMP_PART", "SPOT_PART", "SKY_PART", "MODEL_PARTS"];
    let mut parts = String::new();
    for (i, name) in names.iter().enumerate() {
        let value = k::g3_solids_part(i as u32).unwrap();
        let visibility = if i == 5 { "pub" } else { "pub(crate)" };
        writeln!(parts, "{visibility} const {name}: u32 = {value};").unwrap();
    }
    parts.push_str("pub const RESERVED_PARTS: [u32;5] = [SOLID_PART,STAND_PART,LAMP_PART,SPOT_PART,SKY_PART];\n");
    fs::write(path.join("solid_parts.rs"), parts).unwrap();
    let mut finishes = String::from("pub const FINISHES: &[(&str,Override)]=&[\n");
    for i in 0..k::g3_finish_count().unwrap() {
        let mut buf = [0; 64];
        let n = k::g3_finish_name(i, &mut buf).unwrap() as usize;
        let name = std::str::from_utf8(&buf[..n]).unwrap();
        let value = k::g3_finish(i).unwrap();
        writeln!(
            finishes,
            "({name:?},crate::bridge::from_over(g3_native::{value:?})),"
        )
        .unwrap();
    }
    fs::write(path.join("finish_table.rs"), finishes + "];\n").unwrap();
    let mut files: Vec<_> = fs::read_dir(path)
        .unwrap()
        .map(|p| p.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "wgsl"))
        .collect();
    files.sort();
    fs::create_dir(path.join("kept")).unwrap();
    fs::write(path.join("kept/fixture.src"), SOURCE).unwrap();
    files.push(path.join("kept/fixture.src"));
    let n = k::g3_shader(SOURCE.as_bytes(), true, &mut []).unwrap();
    assert_eq!(n, 0);
    fs::write(path.join("kept/baked.txt"), vec![0u8; n as usize]).unwrap();
    for file in files {
        let src = fs::read(&file).unwrap();
        let n = usize::try_from(k::g3_keep(&src, &mut []).unwrap()).unwrap();
        assert!(n <= src.len() + 1);
        let mut buf = vec![0; n];
        assert_eq!(k::g3_shader(&src, false, &mut buf).unwrap(), n as u64);
        let name = file.file_name().unwrap().to_str().unwrap();
        fs::write(path.join("kept").join(format!("{name}.txt")), buf).unwrap();
    }
    fs::write(
        path.join("lamp_class.rs"),
        format!(
            "pub(crate) const CLASS: u64 = {};\n",
            k::g3_lamp_registration(0).unwrap()
        ),
    )
    .unwrap();
    for i in 0.. {
        let mut buf = [0u8; 64];
        let n = k::g3_lamp_name(i, &mut buf).unwrap() as usize;
        if n == 0 {
            break;
        }
        let name = std::str::from_utf8(&buf[..n]).unwrap();
        println!("lamp {} {name}", k::g3_lamp_list(i).unwrap());
    }
    for i in 0..=1 {
        let mut buf = [0u8; 64];
        let n = k::g3_animation_name(i, &mut buf).unwrap() as usize;
        let name = std::str::from_utf8(&buf[..n]).unwrap();
        println!("animate {} {name}", k::g3_animation_list(i).unwrap());
    }
    for i in 0..=1 {
        let mut buf = [0u8; 64];
        let n = k::g3_socket_name(i, &mut buf).unwrap() as usize;
        let name = std::str::from_utf8(&buf[..n]).unwrap();
        println!("joint {} {name}", k::g3_socket_list(i).unwrap());
    }
    for i in 0..=1 {
        let mut buf = [0u8; 64];
        let n = k::g3_bounce_name(i, &mut buf).unwrap() as usize;
        let name = std::str::from_utf8(&buf[..n]).unwrap();
        println!("bounce {} {name}", k::g3_bounce_list(i).unwrap());
    }
    for i in 0..=1 {
        let mut buf = [0u8; 64];
        let n = k::g3_cloud_name(i, &mut buf).unwrap() as usize;
        let name = std::str::from_utf8(&buf[..n]).unwrap();
        println!("cloud {} {name}", k::g3_cloud_list(i).unwrap());
    }
    for i in 0..=1 {
        let mut buf = [0u8; 64];
        let n = k::g3_atlas_name(i, &mut buf).unwrap() as usize;
        let name = std::str::from_utf8(&buf[..n]).unwrap();
        println!("atlas {} {name}", k::g3_local_shadow_list(i).unwrap());
    }
    let mut name=[0;64];
    let size=k::g3_atlas_name(2,&mut name).unwrap() as usize;
    let atlas=std::str::from_utf8(&name[..size]).unwrap();
    fs::write(path.join("atlas_constants.rs"),format!("pub(crate) const ATLAS_NAME:&str={atlas:?};\npub const MAX_SPOT_OUTER:f32=f32::from_bits({});",k::g3_atlas_limit().unwrap())).unwrap();

    let mut cloud_source=[0;8192];
    let n=k::g3_cloud_source(false,&mut cloud_source).unwrap() as usize;
    std::fs::write("cloud_source.wgsl",&cloud_source[..n]).unwrap();
    for i in 0..=1 {
        let mut buf = [0u8; 48];
        let n = k::g3_glow_name(i, &mut buf).unwrap() as usize;
        let name = std::str::from_utf8(&buf[..n]).unwrap();
        println!("glow {} {name}", k::g3_glow_list(i).unwrap());
    }
    for i in 0..=1 {
        let mut buf = [0u8; 48];
        let n = k::g3_effects_name(i, &mut buf).unwrap() as usize;
        let name = std::str::from_utf8(&buf[..n]).unwrap();
        println!("atmo {} {name}", k::g3_effects_list(i).unwrap());
    }
    for i in 0..=1 {
        let mut buf = [0u8; 64];
        let n = k::g3_particles_name(i, &mut buf).unwrap() as usize;
        let name = std::str::from_utf8(&buf[..n]).unwrap();
        println!("particle {} {name}", k::g3_particles_list(i).unwrap());
    }
    for i in 0..3 {
        let mut buf = [0u8; 32];
        let n = k::g3_particles_3d_symbol(i, &mut buf).unwrap() as usize;
        println!("particle_symbol {i} {}", std::str::from_utf8(&buf[..n]).unwrap());
    }
    for i in 0..3 {
        println!("vertex_format {i} {}", k::g3_vertex_layout(i).unwrap());
    }
    println!("height_limit 0 {}", k::g3_shape_height_limit().unwrap());
    for i in 0..=k::g3_list_count().unwrap() {
        let mut buf = [0u8; 32];
        let n = k::g3_list_name(i, &mut buf).unwrap() as usize;
        println!(
            "look {} {}",
            k::g3_list(i).unwrap(),
            std::str::from_utf8(&buf[..n]).unwrap()
        );
    }
    let mut i = 0;
    loop {
        let mut buf = [0u8; 32];
        let n = k::g3_override_name(i, &mut buf).unwrap() as usize;
        let name = std::str::from_utf8(&buf[..n]).unwrap();
        let width = k::g3_override_width(i).unwrap();
        if width == 0 {
            println!("type {} {}", k::g3_override_id().unwrap(), name);
            break;
        }
        println!("field {width} {name}");
        i += 1;
    }
}
