fn ordered(mode: u32, input: &[u32]) -> Result<Vec<u32>, String> {
    let mut dst = vec![0; input.len()];
    let code = crate::ffi::gb_fields(mode, input, &mut dst).unwrap();
    let low = code as u32;
    match code >> 32 {
        0 => {
            dst.truncate(low as usize);
            Ok(dst)
        }
        1 => Err(format!(
            "unsupported stage interface type at location {low}"
        )),
        2 => Err(format!(
            "unsupported stage interface kind at location {low}"
        )),
        _ => Err("reflection table storage exhausted".into()),
    }
}

fn locations<'a>(
    module: &'a Module,
    binding: &'a Option<Binding>,
    ty: naga::Handle<naga::Type>,
) -> impl Iterator<Item = (u32, naga::Handle<naga::Type>)> + 'a {
    let members = match &module.types[ty].inner {
        TypeInner::Struct { members, .. } => members.as_slice(),
        _ => &[],
    };
    std::iter::once((binding, ty))
        .chain(members.iter().map(|m| (&m.binding, m.ty)))
        .filter_map(|(b, ty)| {
            if let Some(Binding::Location { location, .. }) = b {
                Some((*location, ty))
            } else {
                None
            }
        })
}

pub(crate) fn vertex_types(module: &Module, layouts: &[&[VertexLayout]]) -> Result<(), String> {
    let mut fields = Vec::new();
    let mut kinds = Vec::new();
    let mut names = Vec::new();
    for ep in &module.entry_points {
        if ep.stage != ShaderStage::Vertex {
            continue;
        }
        let start = names.len() as u32;
        names.extend(ep.name.as_bytes());
        for arg in &ep.function.arguments {
            for (location, ty) in locations(module, &arg.binding, arg.ty) {
                let kind = match module.types[ty].inner {
                    TypeInner::Scalar(s) | TypeInner::Vector { scalar: s, .. } => Some(s.kind),
                    _ => None,
                };
                fields.extend([
                    location,
                    kind.map_or(u32::MAX, |k| k as u32),
                    start,
                    ep.name.len() as u32,
                ]);
                kinds.push((&ep.name, kind));
            }
        }
    }
    let attrs = layouts
        .iter()
        .flat_map(|l| l.iter())
        .flat_map(|v| &v.attributes)
        .collect::<Vec<_>>();
    let pairs = attrs
        .iter()
        .flat_map(|a| [a.location, a.format.clone() as u32])
        .collect::<Vec<_>>();
    let code = crate::ffi::gb_conflict(&names, &fields, &pairs).unwrap();
    if code == 0 {
        return Ok(());
    }
    if code == u64::MAX {
        return Err("reflection table storage exhausted".into());
    }
    let attribute = attrs[(code >> 32) as usize - 1];
    let (entry, input) = kinds[code as u32 as usize];
    let location = attribute.location;
    Err(format!(
        "vertex attribute {:?} at location {location} disagrees with entry {entry}'s input {input:?}; fix: match the attribute format to the shader input",
        attribute.format
    ))
}

#[cfg(any(feature = "vulkan", target_os = "windows"))]
pub(crate) fn interfaces(
    module: &Module,
) -> Result<Vec<exact_gpu_manifest::vulkan::StageInterface>, String> {
    use exact_gpu_manifest::vulkan::{ScalarKind, StageInterface, Varying};
    let convert = |input: Vec<u32>| -> Result<Vec<Varying>, String> {
        Ok(ordered(2, &input)?
            .chunks_exact(3)
            .map(|v| Varying {
                location: v[0],
                kind: [ScalarKind::Float, ScalarKind::Sint, ScalarKind::Uint][v[1] as usize],
                components: v[2],
            })
            .collect())
    };
    let project = |b: &Option<Binding>, ty, out: &mut Vec<u32>| {
        for (loc, ty) in locations(module, b, ty) {
            let (kind, n) = match module.types[ty].inner {
                TypeInner::Scalar(s) => (s.kind as u32, 1),
                TypeInner::Vector { scalar, size } => (scalar.kind as u32, size as u32),
                _ => (0, 0),
            };
            out.extend([loc, kind, n]);
        }
    };
    module
        .entry_points
        .iter()
        .map(|ep| {
            let mut inputs = vec![];
            let mut outputs = vec![];
            if ep.stage == ShaderStage::Fragment {
                for arg in &ep.function.arguments {
                    project(&arg.binding, arg.ty, &mut inputs)
                }
            }
            if let Some(r) = &ep.function.result {
                project(&r.binding, r.ty, &mut outputs)
            }
            Ok(StageInterface {
                inputs: convert(inputs)?,
                outputs: convert(outputs)?,
            })
        })
        .collect()
}
