use exact_js_api::{BytecodeFormat, CompiledModule, RuntimeFault};
use ibex_compile::{
    CompileOptions, ModuleFormat, ModuleResolver, ResolveError, ResolveRequest, ResolvedModule,
};
use std::ops::Range;

#[allow(unused_imports)]
mod k {
    include!(env!("JIC_ABI"));
}
#[link(name = "jic", kind = "static")]
extern "C" {}

pub const PACKAGE_MAX_FUNCTIONS: usize = include!(env!("JIC_LIMIT"));

fn strings<'a>(iter: impl Iterator<Item = &'a str>) -> Vec<u8> {
    let mut data = Vec::new();
    for text in iter {
        data.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
        data.extend_from_slice(text.as_bytes());
    }
    data
}

fn text(payload: &[u8], r: u64) -> String {
    String::from_utf8(payload[..r as u32 as usize].to_vec()).unwrap()
}

fn fault(r: u64, data: &[u8]) -> RuntimeFault {
    match r >> 32 {
        3 => RuntimeFault::ForbiddenGlobal {
            name: text(data, r),
        },
        7 => RuntimeFault::InvalidBytecode {
            detail: text(data, r),
        },
        _ => panic!("unexpected K adapter status {r}"),
    }
}

fn admission(
    n: usize,
    mut call: impl FnMut(&mut [u32], &mut [u8], &mut [u8], &mut [u8]) -> Result<u64, k::LaserError>,
) -> Result<(u64, Vec<u8>), RuntimeFault> {
    let mut tokens = vec![0; 36 + 18 * n.min(4096)];
    let mut buf = vec![0; n];
    let mut report = vec![0; 256 + n];
    let mut dst = vec![0; 256 + n];
    loop {
        let r = call(&mut tokens, &mut buf, &mut report, &mut dst).unwrap();
        match r {
            0 | 6 => return Ok((r, dst)),
            3 => tokens.resize(tokens.len() * 2, 0),
            4 => report.resize(report.len() * 2, 0),
            5 => dst.resize(dst.len() * 2, 0),
            _ => return Err(fault(r, &dst)),
        }
    }
}

pub struct BundleInput<'a> {
    source: &'a str,
    bounds: [u32; 2],
}

impl<'a> BundleInput<'a> {
    pub fn admit(
        source: &'a str,
        range: Range<usize>,
        bindings: &'a [(String, String)],
    ) -> Result<Self, RuntimeFault> {
        let locals = strings(bindings.iter().map(|pair| pair.1.as_str()));
        let (_, bytes) = admission(source.len().max(locals.len()), |t, b, r, d| {
            k::jic_admit(
                source.as_bytes(),
                range.start as u64,
                range.end as u64,
                &locals,
                t,
                b,
                r,
                d,
            )
        })?;
        Ok(Self {
            source,
            bounds: [
                u32::from_le_bytes(bytes[..4].try_into().unwrap()),
                u32::from_le_bytes(bytes[4..8].try_into().unwrap()),
            ],
        })
    }
}

struct Graph<'a> {
    modules: &'a [(&'a str, &'a str)],
    names: Vec<u8>,
}
impl ModuleResolver for Graph<'_> {
    fn resolve(&mut self, req: ResolveRequest<'_>) -> Result<ResolvedModule, ResolveError> {
        let mut payload = vec![0; 16 + 10 * req.specifier.len()];
        let r = k::jic_resolve(req.specifier.as_bytes(), &self.names, &mut payload).unwrap();
        if r >> 32 == 7 {
            return Err(ResolveError::new(text(&payload, r)));
        }
        assert_eq!(r >> 32, 1);
        let (id, source) = self.modules[r as u32 as usize];
        Ok(ResolvedModule {
            id: id.into(),
            source: source.into(),
            format: match payload[0] {
                0 => ModuleFormat::Esm,
                _ => unreachable!(),
            },
            package_id: String::from_utf8(payload[3..6].to_vec()).unwrap(),
            side_effects: payload[1] != 0,
            inject_globals: vec![String::new(); payload[2] as usize],
        })
    }
}

pub fn compile_module(name: &str, source: &str) -> Result<CompiledModule, RuntimeFault> {
    let mut opts = [0; 4];
    let (status, _) = admission(source.len(), |t, b, r, d| {
        k::jic_compile_module(name.as_bytes(), source.as_bytes(), t, b, r, d, &mut opts)
    })?;
    assert_eq!(status, 6);
    backend(name, source, &[], opts)
}

pub fn compile_bundle(
    name: &str,
    input: &BundleInput<'_>,
    range: Option<Range<usize>>,
) -> Result<CompiledModule, RuntimeFault> {
    let mut opts = [0; 4];
    let mut dst = [0; 128];
    let present = range.is_some();
    let bounds = range.unwrap_or_default();
    let r = k::jic_compile_bundle(
        name.as_bytes(),
        input.bounds[0],
        input.bounds[1],
        present,
        bounds.start as u64,
        bounds.end as u64,
        &mut dst,
        &mut opts,
    )
    .unwrap();
    if r != 6 {
        return Err(fault(r, &dst));
    }
    backend(name, input.source, &[], opts)
}

pub fn compile_module_graph(
    entry: &str,
    modules: &[(&str, &str)],
) -> Result<CompiledModule, RuntimeFault> {
    let mut opts = [0; 4];
    let r = k::jic_compile_module_graph(entry.as_bytes(), &mut opts).unwrap();
    assert_eq!(r, 6);
    backend(entry, "", modules, opts)
}

// Integration only. Calls to the unported external compiler count as Rust.
fn backend(
    name: &str,
    source: &str,
    modules: &[(&str, &str)],
    o: [u32; 4],
) -> Result<CompiledModule, RuntimeFault> {
    let mut opts = CompileOptions::default();
    opts.filename = name.into();
    opts.is_typescript = o[0] != 0;
    opts.return_module_namespace = o[1] != 0;
    opts.limits.max_functions = o[3] as usize;
    let mut bytes = vec![0; 2048];
    let names = strings(modules.iter().map(|pair| pair.0));
    let input = if o[2] != 0 {
        let mut reason = vec![0; 16 + 10 * name.len()];
        let row = k::jic_resolve(name.as_bytes(), &names, &mut reason).unwrap();
        if row >> 32 == 7 {
            let mut tmp = vec![0; name.len() + reason.len() + 2];
            let mut msg = vec![0; tmp.len() + name.len() + 32];
            let r = k::jic_missing_entry(
                name.as_bytes(),
                &reason[..row as u32 as usize],
                &mut tmp,
                &mut msg,
            )
            .unwrap();
            return Err(fault(r, &msg));
        }
        assert_eq!(row >> 32, 1);
        modules[row as u32 as usize].1
    } else {
        source
    };
    let code = k::jic_lower(
        name.as_bytes(),
        input.as_bytes(),
        opts.is_typescript,
        &mut bytes,
    )
    .unwrap();
    let result = if code >> 32 == 2 {
        bytes.truncate(code as u32 as usize);
        Ok(bytes)
    } else if o[2] != 0 {
        assert_eq!(code, 6);
        ibex_compile::compile_with_resolver(name, &mut Graph { modules, names }, &opts)
    } else {
        assert_eq!(code, 6);
        ibex_compile::compile_module_with_exports(source, &opts)
    };
    let ok = result.is_ok();
    let data = result.unwrap_or_else(|err| err.to_string().into_bytes());
    let mut dst = vec![0; name.len() + data.len() + 32];
    let r = k::jic_finish(name.as_bytes(), ok, &data, &mut dst).unwrap();
    if r >> 32 != 2 {
        return Err(fault(r, &dst));
    }
    let bytes = dst.split_off(name.len());
    Ok(CompiledModule {
        name: String::from_utf8(dst).unwrap(),
        format: BytecodeFormat::Ibex,
        bytes: bytes[..r as u32 as usize].to_vec(),
    })
}
