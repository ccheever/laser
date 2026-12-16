#![allow(dead_code)]
mod gltf_json;
mod gltf_accessor;
mod gltf_document;
mod document;
mod ktx;
mod disk;
mod walk;
mod motion;
mod palette;
mod examples;
mod sources;
mod gltf_animation;
mod animation;
mod simulation;
mod admission;
mod publish;
mod skin;
mod pose;
mod materials;
mod game;
mod bake;
mod sprite;
mod sheet;
mod model_facts;
mod models;
mod resample;
mod budget;
include!("model.rs");
mod settings;
mod other;
mod png;
mod zlib;
mod astc;
mod wav;
#[path = "encode.rs"]
mod encode;
use encode::{Deflate, Png};
use exact_game_asset_bake::inflate::adler32;
use std::fmt::Write;

fn hex(s: &[u8]) -> String {
    let mut text = String::new();
    for b in s {
        write!(text, "{b:02x}").unwrap();
    }
    text
}

fn adler(s: &[u8]) {
    println!("adler {} {}", adler32(s), hex(s));
}

fn main() {
    sources::harvest();
    animation::harvest();
    ktx::harvest();
    ktx::blocks();
    disk::harvest();
    disk::directory();
    sprite::harvest();
    sprite::layers();
    sprite::timelines();
    sprite::binding();
    bake::harvest();
    bake::shapes();
    bake::transactions();
    materials::harvest();
    materials::trees();
    materials::geometry();
    motion::harvest();
    motion::curves();
    palette::harvest();
    examples::harvest();
    examples::bundles();
    simulation::harvest();
    admission::harvest();
    publish::harvest();
    publish::variants();
    pose::harvest();
    walk::harvest();
    sheet::harvest();
    model_facts::harvest();
    resample::harvest();
    document::harvest();
    document::getters();
    document::accessors();
    document::budgets();
    settings::harvest();
    zlib::harvest();
    png::harvest();
    other::harvest();
    other::refusals();
    wav::harvest();
    astc::harvest();
    // The input to the test encoder's final Adler call in tests/png.rs.
    let pixels: Vec<u8> = (0..=255).collect();
    let samples: Vec<_> = pixels.iter().map(|&v| u16::from(v)).collect();
    adler(&encode::scanlines(&Png {
        width: 1, height: 64, colour: 6, depth: 8, samples: &samples,
        palette: &[], trns: None, deflate: Deflate::Fixed,
    }));
    adler(&[0; 64]);
    adler(&[0; (13 * 4 + 1) * 11]);
    let mut state = 0xabc0_0042u32;
    for n in [0, 1, 2, 7, 255, 256, 5551, 5552, 5553, 11105] {
        adler(&vec![255; n]);
        let bytes: Vec<_> = (0..n).map(|_| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state >> 24) as u8
        }).collect();
        adler(&bytes);
    }
}
