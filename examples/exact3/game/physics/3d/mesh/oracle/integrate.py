"""Seal-only field projection for geometry's isolated provider checks.

The full mesh check uses overlay.install and full.execute.
"""
from pathlib import Path


def install(src,alias="mesh_bridge"):
    text=src.read_text()
    text=text[:text.index("impl Data for TriMesh3D")]+text[text.index("/// TwoSum"):]
    text=text.replace("pub struct TriMesh3D {","pub struct TriMesh3D {\n    pub(super) store: Vec<u32>,")
    start=text.index("impl TriMesh3D {\n    /// Front faces")
    end=text.index("    // The shared endpoints",start)
    bridge=Path("mesh/oracle/adapter/seal.rs").read_text().replace("use mesh_bridge as k;",f"use {alias} as k;")
    src.write_text(text[:start]+bridge+"\nimpl TriMesh3D {\n"+text[end:])
    # A transient source patch may have ghost triangles that cannot be
    # sealed as a regular mesh. Only its topology is visible to Data.
    patch=src.with_name("source_mesh.rs")
    anchor="        let mut mesh = Self {"
    assert patch.read_text().count(anchor)==1
    patch.write_text(patch.read_text().replace(anchor,anchor+"""
            store: {
                let mut words=vec![0;11];
                words[0]=vertices.len().try_into().unwrap();
                words[1]=triangles.len().try_into().unwrap();
                for v in &vertices {words.extend([v.x.to_bits(),v.y.to_bits(),v.z.to_bits()]);}
                words.extend(triangles.iter().flatten());
                words
            },"""))
