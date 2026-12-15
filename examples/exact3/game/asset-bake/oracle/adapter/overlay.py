"""Construct a private game workspace. All reference tests stay byte identical."""
import filecmp
import os
from pathlib import Path
import shutil
import subprocess
import sys

root = Path(os.environ['RUST_TREE'])
dst = Path(os.environ['CARGO_TARGET_DIR']) / "integration"
dst.mkdir(exist_ok=True)
s = Path(os.environ['S'])
here = Path(__file__).resolve().parent


def siblings(parent, exclude):
    (dst / parent).mkdir(exist_ok=True)
    for child in (root / parent).iterdir():
        link = dst / parent / child.name
        if child.name not in exclude and not link.is_symlink():
            link.symlink_to(child)


siblings('', {'game', 'target', '.git'})
siblings('game', {'scene-text', 'asset-bake', 'target', 'Cargo.toml', 'Cargo.lock'})
game = dst / 'game'
# Cargo normalizes manifest paths with .. before opening them. A symlink
# here would put the nested look-build manifests under the reference tree.
scene = game / "scene-text"
if scene.is_symlink():
    scene.unlink()
elif scene.exists():
    shutil.rmtree(scene)
shutil.copytree(root/'game/scene-text', scene)
for name in ['Cargo.toml', 'Cargo.lock']:
    shutil.copyfile(root / 'game' / name, game / name)
ref = root / 'game/asset-bake'
crate = game / 'asset-bake'
if crate.exists():
    shutil.rmtree(crate)
shutil.copytree(ref, crate)
src = crate / 'src'
# Keep the generated unsafe bindings isolated from the safe facade.
bridge = game / 'ab_bridge'
bridge.mkdir(exist_ok=True)
(bridge / 'Cargo.toml').write_text("""[package]
name = "ab_bridge"
version = "0.1.0"
edition = "2021"
[lib]
path = "bake.rs"
""")
shutil.copy(s / 'abi/bake.rs', bridge)
shutil.copy(s / 'libbake.a', bridge)
(bridge / "build.rs").write_text("""fn main() {
    println!("cargo:rustc-link-search=native={}", env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=bake");
    println!("cargo:rerun-if-changed=libbake.a");
}
""")
manifest = crate / 'Cargo.toml'
manifest.write_text(manifest.read_text().replace('[dependencies]', '[dependencies]\nab_bridge = { path = "../ab_bridge" }'))
lock = game / 'Cargo.lock'
content = lock.read_text().replace('name = "exact-game-asset-bake"\nversion = "0.1.0"\ndependencies = [',
                                  'name = "exact-game-asset-bake"\nversion = "0.1.0"\ndependencies = [\n "ab_bridge",')
lock.write_text(content.replace('[[package]]', '[[package]]\nname = "ab_bridge"\nversion = "0.1.0"\n\n[[package]]', 1))


def replace(filename, start, end, code):
    path = src / filename
    data = path.read_text()
    i = data.index(start)
    j = data.index(end, i) if end else len(data)
    path.write_text(data[:i] + code + '\n' + data[j:])


shutil.copy(here / "inflate.rs", src)
for path in (ref / 'tests').rglob('*'):
    if path.is_file():
        assert filecmp.cmp(path, crate / path.relative_to(ref), shallow=False)
replace('wav.rs', 'fn le16', None, (here / 'wav.rs').read_text())
shutil.copy(here / 'astc.rs', src)
shutil.copy(here / "png.rs", src)
replace('lib.rs', 'pub fn nearest', '/// A behaviour', (here / 'nearest.rs').read_text())
replace('layout.rs', 'pub fn place', None, (here / 'placement.rs').read_text())
replace('facts.rs','pub fn wav_facts', '#[cfg(test)]', (here / 'facts.rs').read_text())
replace('facts.rs','use crate::wav;', 'use crate::Fault;', '')
replace('settings.rs', '    pub fn resolved', '\n}\n', """
    pub fn resolved(&self) -> Vec<Encoding> {
        use Encoding::*;
        let tags: Vec<u8> = match self {
            Self::Rgba8 => vec![0],
            Self::Single(enc) => vec![*enc as u8],
            Self::Variants(list) => list.iter().map(|&v|v as u8).collect(),
        };
        let mut result = [0;4];
        let n = ab_bridge::ab_resolved(&tags,&mut result).unwrap();
        result[..n as usize].iter().map(|&v|[Rgba8,Astc4x4,Astc8x8,Bc7][v as usize]).collect()
    }
""")
shutil.copy(here/'document.rs',src/'gltf_document.rs')
replace('gltf_json.rs','pub(crate) fn parse',None,'pub(crate) use crate::gltf_document::parse;')
shutil.copy(here/'accessor.rs',src/'gltf_accessor.rs')
j=src/'gltf_json.rs'
j.write_text(j.read_text().replace('enum Json {','enum Json {\n    Document(Box<Json>, Vec<u32>, Vec<u8>),').replace(
    'Self::Object(rows) => rows','Self::Document(root, _, _) => root.get(key),\n            Self::Object(rows) => rows'))
replace('settings.rs','#[derive(Clone, Debug, PartialEq)]\nenum Tok',None,(here/'settings.rs').read_text())
replace('gltf_animation_budget.rs','use crate::gltf_accessor::Accessor;', 'use crate::gltf_json::Json;', '')
replace('gltf_animation_budget.rs','    fn charge(',None,(here/'budget.rs').read_text())
replace('model_picture.rs','pub fn transcode_record_to_astc4x4','/// Builds a deduplicated',(here/'transcode.rs').read_text())
replace('compress.rs','/// ASTC 2D LDR block','/// KTX2 12-byte','')
replace('compress.rs','const VK_FORMAT_BC7_UNORM_BLOCK',None,(here/'blocks.rs').read_text()+(here/'ktx.rs').read_text())
replace('compress.rs','use exact_game_asset::model_picture::','/// Monotonic','use exact_game_asset::model_picture::Encoding;')
replace('model_picture.rs','pub(crate) fn build_rgba_chain','fn picture_fault',(here/'resample.rs').read_text())
replace('model_picture.rs','fn first_level','pub fn transcode_record_to_astc4x4','')
replace('model_picture.rs','use exact_game_asset::model_picture::','use exact_game_asset::AssetBundle;', 'use exact_game_asset::model_picture::{self, Encoding};')
replace('model_picture.rs','use exact_game_core::math;','/// Decodes a PNG once','')
replace('disk.rs','/// A temporary file', '/// A bake on a directory, made','')
replace('disk.rs','pub fn write_dir_between(', '/// Bakes the files under `assets` into',(here/'publish.rs').read_text())
replace('disk.rs','    for row in bytes.chunks_exact(24)', '    memo\n}',"""
    let mut index=0;
    let mut words=[0;3];
    let mut name=[0;24];
    while ab_bridge::ab_memo_row(&bytes,index,&mut words,&mut name).unwrap(){
        index+=1;
        if let Ok(record)=std::fs::read(out.join(std::str::from_utf8(&name).unwrap())){
            let [key,digest,size]=words;
            memo.0.insert(key,Made{digest,clips:vec![],source:[size as u32,(size>>32) as u32],record:record.into()});
        }
    }
""")
replace('layout.rs','/// The rectangles a picture', '/// A picture to place:',(here/'sheet.rs').read_text())
replace('layout.rs','use exact_game_asset::record::{self,','Rect, Sampling};','use exact_game_asset::record::{')
replace('facts.rs','impl FitContract {', '/// Bakes raw glTF/GLB',(here/'model_facts.rs').read_text())
replace('facts.rs','/// Deterministically scales', 'pub fn wav_facts','')
replace('facts.rs','use exact_game_asset::animation::AnimatedModel;', '/// Geometric and structural', '#[cfg(test)]\nuse exact_game_asset::{animation::AnimatedModel,model::HEADER};')
replace('disk.rs','fn walk(', '/// The memo:',(here/'walk.rs').read_text())
