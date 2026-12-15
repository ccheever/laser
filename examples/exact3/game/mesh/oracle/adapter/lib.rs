use exact_game_core::math::{Pose, Vec3};
use exact_game_core::{components, Owner};
use exact_game_render_core::{
    Batch, Changes, Draw, GeometryId, Pass, PayloadId, Pipeline, PipelineId, Placed, Producer,
    Records, Registrar, Reported, Role, VertexFormat, ViewMath,
};
use std::ops::Range;

/// A model a [`Meshes`] producer was given: its place among them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ModelId(pub u32);

/// One vertex of a model.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    /// Where it is, in the space of the part that draws it.
    pub position: Vec3,
    pub colour: [u8; 4],
}

/// One part of a model.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    /// The model's indices it draws, as triangles.
    pub indices: Range<u32>,
    /// Where the part is in the model.
    pub pose: Pose,
    /// Its material: multiplies each vertex's colour, channel by channel.
    pub tint: [u8; 4],
}

/// A mesh as data: vertices, the indices that draw them, and its parts.
#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub parts: Vec<Part>,
}

/// A model drawn at its owner's pose: on an entity, at the entity's world pose; on
/// a look instance, at the instance's `Place`.
#[derive(Clone, Debug, PartialEq)]
pub struct Mesh {
    pub model: ModelId,
    /// Multiplies every part's colour for this owner alone.
    pub tint: [u8; 4],
}

/// A tint for one part of a model, in place of the one the model gives it, for
/// every owner of the model in every view. The part has its own tint again when
/// the look is gone. One look tints a part; a second for the same part is refused.
#[derive(Clone, Debug, PartialEq)]
pub struct PartTint {
    pub model: ModelId,
    pub part: u32,
    pub tint: [u8; 4],
}

components! {
    looks: [Mesh, PartTint],
}

/// A behaviour broken on purpose, for a check to refuse.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshFault {
    /// Every record is drawn with every part's range.
    EveryPart,
    /// Each record has a material of its own.
    MaterialEach,
    /// The last part's upper key overlaps the model bits.
    LastPartWrap,
    /// A transfer claims its destination before changed owners release theirs.
    TintBeforeRelease,
    /// A model is admitted after its record's model bits are full.
    ModelLimitIgnored,
    /// Tint targets are checked only after previous claims have been released.
    TintWithoutPreflight,
}

/// The bytes of a vertex: three floats and four bytes of colour.
const VERTEX: [VertexFormat; 2] = [VertexFormat::Float32x3, VertexFormat::Unorm8x4];
/// The bytes of a material: a part's pose and its tint, laid out as the shader's
/// `MeshMaterial`.
const MATERIAL: usize = 48;

#[cfg(not(exact_baked_shaders))]
fn shader() -> String {
    let len = k::gmsh_shader(&mut []).unwrap() as usize;
    let mut bytes = vec![0; len];
    k::gmsh_shader(&mut bytes).unwrap();
    String::from_utf8(bytes).unwrap()
}

mod k {
    include!(env!("PORT_ABI"));
}

use exact_game_core::data::refusal::{raise_refusal, Refusal};

fn pose(p: Pose) -> [f32; 10] {
    let (t, q, s) = (p.translation, p.rotation, p.scale);
    [t.x, t.y, t.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z]
}
pub struct Meshes {
    state: [u32; 7],
    models: Vec<u32>,
    vertices: Vec<k::GmshVertex>,
    indices: Vec<u32>,
    parts: Vec<u32>,
    payloads: Vec<Option<PayloadId>>,
    drawn: Option<([PipelineId; 2], GeometryId)>,
    owners: Vec<u8>,
}
impl Default for Meshes {
    fn default() -> Self {
        Self::new()
    }
}
impl Meshes {
    pub fn new() -> Self {
        let mut state = [0; 7];
        k::gmsh_init(&mut state).unwrap();
        Self {
            state,
            models: vec![],
            vertices: vec![],
            indices: vec![],
            parts: vec![],
            payloads: vec![],
            drawn: None,
            owners: Vec::new(),
        }
    }
    pub fn linear(mut self) -> Self {
        k::gmsh_linear(&mut self.state).unwrap();
        self
    }
    #[cfg(debug_assertions)]
    pub fn inject(&mut self, fault: MeshFault) {
        k::gmsh_inject(&mut self.state, fault as u32).unwrap();
    }
    pub fn model(&mut self, m: Model) -> ModelId {
        let id = self.state[3];
        let vertices = u32::try_from(m.vertices.len()).expect("mesh vertex count");
        let mut size = [0; 4];
        let mut args = [0; 2];
        let ranges = m
            .parts
            .iter()
            .flat_map(|p| [p.indices.start, p.indices.end])
            .collect::<Vec<_>>();
        match k::gmsh_reserve(
            &self.state,
            vertices,
            &m.indices,
            &ranges,
            &mut size,
            &mut args,
        )
        .unwrap()
        {
            0 => {}
            5 => panic!("mesh storage exceeds the u32 ABI"),
            1200 => raise_refusal(Refusal {
                code: "E1200",
                arguments: args.into_iter().map(Into::into).collect(),
            }),
            1 => panic!("model {id} is given to a producer a renderer has: give every model first"),
            2 => panic!(
                "model {id} has an index past its {vertices} vertices: index the vertices given"
            ),
            3 => panic!(
                "model {id} has {} parts: a model has from 1 to 256",
                m.parts.len()
            ),
            4 => {
                let n = size[0];
                let r = &m.parts[n as usize].indices;
                panic!("part {n} of model {id} draws indices {r:?} of {}: a part is whole triangles of the model's indices",m.indices.len())
            }
            _ => unreachable!(),
        }
        let base = self.vertices.len();
        self.vertices.reserve(size[1] as usize);
        self.vertices
            .extend(m.vertices.iter().map(|v| k::GmshVertex {
                x: v.position.x.to_bits(),
                y: v.position.y.to_bits(),
                z: v.position.z.to_bits(),
                colour: u32::from_le_bytes(v.colour),
            }));
        let mats = m
            .parts
            .iter()
            .flat_map(|p| {
                pose(p.pose)
                    .map(f32::to_bits)
                    .into_iter()
                    .chain([u32::from_le_bytes(p.tint)])
            })
            .collect::<Vec<_>>();
        self.models.resize(size[0] as usize, 0);
        self.indices.resize(size[2] as usize, 0);
        self.parts.resize(size[3] as usize, 0);
        let id = k::gmsh_append(
            &mut self.state,
            &mut self.models,
            &mut self.indices,
            &mut self.parts,
            &self.vertices[base..],
            size[1],
            &m.indices,
            &ranges,
            &mats,
        )
        .unwrap();
        self.payloads.resize(self.state[6] as usize, None);
        ModelId(id)
    }
    fn geometry(&self) -> Vec<u8> {
        const ROWS: usize = 65536;
        const STRIDE: usize = std::mem::size_of::<k::GmshVertex>();
        let mut bytes = vec![0; self.vertices.len() * STRIDE];
        for (src, dst) in self
            .vertices
            .chunks(ROWS)
            .zip(bytes.chunks_mut(ROWS * STRIDE))
        {
            let written = k::gmsh_pack(src, src.len().try_into().unwrap(), dst).unwrap();
            assert_eq!(written as usize, dst.len());
        }
        bytes
    }
    fn missing(&self, model: u32, part: u32) -> ! {
        panic!("a look names part {part} of model {model}, and the producer was given {} models: name a part of a model given to `Meshes::model`",self.state[3])
    }
    fn material(&self, slot: u32, tint: u32) -> [u8; MATERIAL] {
        let mut bytes = [0; MATERIAL];
        k::gmsh_material(&self.parts, slot, tint, &mut bytes).unwrap();
        bytes
    }
}
impl Producer for Meshes {
    fn register(&mut self, r: &mut Registrar<'_>) {
        let mut desc = [0; 12];
        k::gmsh_register(&mut self.state, &mut desc).unwrap();
        let mut geometry = None;
        let mut colour = None;
        for op in &desc[2..] {
            match op {
                0 => break,
                1 => r.name("meshes"),
                2 => r.look::<Mesh>(),
                3 => r.look::<PartTint>(),
                4 => exact_game_render_core::shader_baked_or!(r, shader()),
                5 => r.shader_part(1, &[]),
                6 => r.payload(desc[0] as usize),
                7 => panic!("a `Meshes` producer has no model: give it one (`Meshes::model`) before it is added"),
                8 => geometry = Some(r.geometry(&VERTEX, self.geometry(), Some(self.indices.clone()))),
                9 | 10 => {
                    let pipeline = Pipeline::new(Role::Color, "mesh_vertex", &VERTEX).fragment("mesh_fragment");
                    colour = Some(if *op == 10 {r.scene_pipeline(pipeline)} else {r.pipeline(pipeline)});
                },
                11 => {
                    let depth = r.pipeline(Pipeline::new(Role::DepthOnly, "mesh_vertex", &VERTEX));
                    self.drawn = Some(([colour.unwrap(), depth], geometry.unwrap()));
                },
                _ => unreachable!(),
            }
        }
    }
    fn sync(&mut self, changes: &Changes<'_>, out: &mut Records<'_>) {
        let scope = out.view().map_or(u64::MAX, |v| u64::from(v.0));
        let meshes: Vec<_> = changes.of::<Mesh>().collect();
        let tints: Vec<_> = changes.of::<PartTint>().collect();
        let ids: Vec<_> = meshes
            .iter()
            .flat_map(|(_, m)| [m.map_or(0, |m| m.model.0), u32::from(m.is_some())])
            .collect();
        let mut rows = Vec::new();
        let mut log = vec![0; 3 + tints.len() * 4];
        for &(owner, t) in &tints {
            let at = self.owners.len();
            let (tag, a, b, key) = match owner {
                Owner::Entity(e) => (0, e.index, e.generation, &[][..]),
                Owner::Instance { scope: (a, b), key } => (1, *a, *b, &key[..]),
            };
            self.owners.extend(
                u32::try_from(key.len())
                    .ok()
                    .and_then(|n| n.checked_add(9))
                    .expect("owner key size")
                    .to_le_bytes(),
            );
            self.owners.push(tag);
            self.owners.extend(a.to_be_bytes());
            self.owners.extend(b.to_be_bytes());
            self.owners.extend(key);
            let (id, part, color) = t.map_or((0, 0, 0), |t| {
                (t.model.0, t.part, u32::from_le_bytes(t.tint))
            });
            rows.extend([
                u32::try_from(at).expect("owner pool offset"),
                id,
                part,
                color,
                0,
                t.is_some() as u32,
            ]);
        }
        // The merge buffers are reused for preflight, releases and compaction.
        let mut work = vec![
            0;
            if tints.is_empty() {
                0
            } else {
                self.owners.len() + self.payloads.len() + 1
            }
        ];
        let count = k::gmsh_tokens(&self.owners, &mut rows, &mut work).unwrap();
        assert_eq!(count as usize, tints.len());
        let code = k::gmsh_sync(
            &self.state,
            &self.models,
            &mut self.parts,
            &ids,
            &rows,
            scope,
            &mut log,
            &mut work,
        )
        .unwrap();
        if !rows.is_empty() {
            let used = k::gmsh_collect(&mut self.owners, &mut self.parts, &mut work).unwrap();
            self.owners.truncate(used as usize);
        }
        for row in log[3..].chunks_exact(2).take(log[2] as usize) {
            out.update_payload(
                self.payloads[row[0] as usize].unwrap(),
                &self.material(row[0], row[1]),
            );
        }
        match code {
            0 => {}
            1 => self.missing(log[0], log[1]),
            2 => panic!(
                "two `PartTint` looks tint part {} of model {}: declare one a part",
                log[1], log[0]
            ),
            _ => unreachable!(),
        }
        for ((owner, m), id) in meshes.into_iter().zip(ids.chunks_exact(2)) {
            let model = id[0];
            let old = out.record(owner, 0).map_or(u32::MAX, |r| r.words[1]);
            let mut counts = [0; 2];
            if !k::gmsh_change(&self.models, old, model, id[1] != 0, &mut counts).unwrap() {
                self.missing(model, 0)
            }
            for part in 0..counts[0] {
                out.remove(owner, part);
            }
            for part in 0..counts[1] {
                let index = match owner {
                    Owner::Entity(e) => e.index,
                    Owner::Instance { .. } => u32::MAX,
                };
                let mut cmd = [0; 5];
                let key = k::gmsh_record(
                    &self.state,
                    &self.models,
                    &mut self.parts,
                    model,
                    part,
                    index,
                    u32::from_le_bytes(m.unwrap().tint),
                    &mut cmd,
                )
                .unwrap();
                let slot = cmd[0] as usize;
                let payload = match cmd[4] {
                    0 => self.payloads[slot].unwrap(),
                    1 => {
                        let h = out.payload(&self.material(cmd[0], cmd[1]));
                        self.payloads[slot] = Some(h);
                        k::gmsh_bound(&mut self.parts, cmd[0]).unwrap();
                        h
                    }
                    2 => out.payload(&self.material(cmd[0], cmd[1])),
                    _ => unreachable!(),
                };
                out.set(
                    owner,
                    part,
                    Draw::new(key).payload(payload).words([cmd[2], cmd[3]]),
                );
            }
        }
    }
    fn draw(&self, role: Role, pass: &mut Pass<'_>) {
        let (pipes, geometry) = self.drawn.expect("a registered producer");
        for model in 0..self.state[3] {
            for part in 0..self.models[(4 * model + 3) as usize] {
                let mut b = [0; 5];
                let pipeline = k::gmsh_draw(
                    &self.state,
                    &self.models,
                    &self.parts,
                    model,
                    part,
                    matches!(role, Role::DepthOnly),
                    &mut b,
                )
                .unwrap();
                pass.draw(
                    Batch::new(pipes[pipeline as usize], geometry)
                        .range(
                            u32::try_from(b[2]).expect("first index"),
                            u32::try_from(b[3]).expect("index count"),
                        )
                        .base_vertex(i32::try_from(b[4]).expect("base vertex"))
                        .keys(b[0]..b[1]),
                );
            }
        }
    }
    fn report(&self, view: &ViewMath, out: &mut Reported<'_>) {
        out.each(|v| {
            let mut r = [0; 6];
            let [look, id] = v.record.words;
            if !k::gmsh_report(
                &self.models,
                &self.parts,
                id,
                look,
                v.payload,
                &pose(v.pose),
                view.matrix(),
                &view.viewport(),
                &mut r,
            )
            .unwrap()
            {
                return None;
            }
            Some(
                Placed::new(
                    [r[0], r[1], r[2], r[3]].map(f32::from_bits),
                    f32::from_bits(r[4]),
                )
                .tint(r[5].to_le_bytes()),
            )
        });
    }
}
