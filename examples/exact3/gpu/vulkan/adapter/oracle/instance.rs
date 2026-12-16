// Script only the native loader and provider inputs. The included code
// constructs the original ash chains while its stack storage is live.
use ash::{ext, khr, vk};
use std::{
    cell::Cell,
    ffi::CStr,
    io::Write,
    sync::{Arc, Mutex},
};
type Diagnostics = Mutex<Vec<String>>;
include!("gv_platform.inc");

thread_local! {
    static LOADER: Cell<(u32,u32)> = const {Cell::new((0,0))};
    static ENGINE: Cell<bool> = const {Cell::new(false)};
}
mod model {
    pub struct Selection {
        pub engine: bool,
    }
    pub fn matched() -> Selection {
        Selection {
            engine: super::ENGINE.get(),
        }
    }
    impl Selection {
        pub fn log(&self, _: impl FnOnce() -> String) {}
    }
}
struct Entry {
    available: Vec<u64>,
    fail: bool,
}
impl Entry {
    unsafe fn load() -> Result<Self, &'static str> {
        if LOADER.get().0 == 2 {
            Err("absent")
        } else {
            Ok(Self {
                available: vec![],
                fail: false,
            })
        }
    }
    unsafe fn try_enumerate_instance_version(&self) -> Result<Option<u32>, vk::Result> {
        let (status, v) = LOADER.get();
        if status != 0 {
            Err(vk::Result::ERROR_INITIALIZATION_FAILED)
        } else {
            Ok((v != 0).then_some(v))
        }
    }
    unsafe fn enumerate_instance_extension_properties(
        &self,
        _: Option<&CStr>,
    ) -> Result<Vec<vk::ExtensionProperties>, vk::Result> {
        if self.fail {
            return Err(vk::Result::ERROR_INITIALIZATION_FAILED);
        }
        Ok(self
            .available
            .iter()
            .map(|&id| {
                vk::ExtensionProperties::default()
                    .extension_name(name(id))
                    .unwrap()
            })
            .collect())
    }
}
fn version() -> Result<u32, String> {
    include!("gv_version.inc")
}
const OTHER: u64 = (1 << 56) + 9;
const NAMES: [(u64, &CStr); 11] = [
    (1, khr::surface::NAME),
    (2, ext::headless_surface::NAME),
    (3, khr::xlib_surface::NAME),
    (4, khr::wayland_surface::NAME),
    (5, khr::android_surface::NAME),
    (6, ext::surface_maintenance1::NAME),
    (7, khr::get_surface_capabilities2::NAME),
    (8, ext::debug_utils::NAME),
    (9, c"VK_vendor_one"),
    (10, c"VK_vendor_two"),
    (OTHER, c"VK_vendor_three"),
];
fn name(id: u64) -> &'static CStr {
    NAMES.iter().find(|item| item.0 == id).unwrap().1
}
struct Provider(Vec<&'static CStr>);
impl Provider {
    fn instance_extensions(&self) -> &[&'static CStr] {
        &self.0
    }
}
#[derive(Debug)]
struct Plan {
    maintenance: bool,
    extensions: Vec<u64>,
    app: [u64; 7],
}
fn inspect(info: &vk::InstanceCreateInfo<'_>, maintenance: bool) -> Plan {
    // SAFETY: Called inside Instance::open before the borrowed chain expires.
    unsafe {
        let app = &*info.p_application_info;
        if app.application_version != 0 {
            assert_eq!(CStr::from_ptr(app.p_application_name), c"wgpu");
            assert_eq!(CStr::from_ptr(app.p_engine_name), c"wgpu-hal");
        } else {
            assert!(app.p_application_name.is_null() && app.p_engine_name.is_null());
        }
        let mut extensions = vec![];
        for i in 0..info.enabled_extension_count as usize {
            let ext = CStr::from_ptr(*info.pp_enabled_extension_names.add(i));
            extensions.push(NAMES.iter().find(|item| item.1 == ext).unwrap().0);
        }
        let mut fields = [
            app.api_version as u64,
            app.application_version as u64,
            app.engine_version as u64,
            info.enabled_layer_count as u64,
            0,
            0,
            0,
        ];
        if !info.p_next.is_null() {
            assert_eq!(
                CStr::from_ptr(*info.pp_enabled_layer_names),
                c"VK_LAYER_KHRONOS_validation"
            );
            let debug = &*info.p_next.cast::<vk::DebugUtilsMessengerCreateInfoEXT>();
            assert_eq!(
                debug.s_type,
                vk::StructureType::DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT
            );
            assert!(debug.pfn_user_callback.is_some() && !debug.p_user_data.is_null());
            fields[5] = debug.message_severity.as_raw() as u64;
            fields[6] = debug.message_type.as_raw() as u64;
            let layers = &*debug.p_next.cast::<vk::LayerSettingsCreateInfoEXT>();
            assert_eq!(
                layers.s_type,
                vk::StructureType::LAYER_SETTINGS_CREATE_INFO_EXT
            );
            assert!(layers.p_next.is_null());
            assert_eq!(layers.setting_count, 2);
            for (i, expected) in [c"validate_sync", c"validate_best_practices"]
                .iter()
                .enumerate()
            {
                let setting = &*layers.p_settings.add(i);
                assert_eq!(CStr::from_ptr(setting.p_setting_name), *expected);
                assert_eq!(
                    CStr::from_ptr(setting.p_layer_name),
                    c"VK_LAYER_KHRONOS_validation"
                );
                assert_eq!(setting.ty, vk::LayerSettingTypeEXT::BOOL32);
                assert_eq!(setting.value_count, 1);
                fields[4] |= (*setting.p_values.cast::<u32>() as u64) << i;
            }
        }
        Plan {
            maintenance,
            extensions,
            app: fields,
        }
    }
}
fn plan(
    entry: Entry,
    api: u32,
    validation: bool,
    platform: Option<SurfacePlatform>,
    provider: Option<&Provider>,
) -> Result<Plan, String> {
    include!("gv_instance.inc")
}
fn start(out: &mut std::fs::File, q: &[u64]) {
    writeln!(
        out,
        "start {}",
        q.iter().map(u64::to_string).collect::<Vec<_>>().join(",")
    )
    .unwrap();
}
fn step(out: &mut std::fs::File, q: &mut [u64], status: u32, op: u32, fields: &[(usize, u64)]) {
    assert_eq!(
        runtime_bridge::gv_instance_next(q, status, 0).unwrap(),
        op,
        "request mismatch {q:?}"
    );
    assert_eq!(q[0], op as u64);
    for &(i, x) in fields {
        assert_eq!(q[i], x, "field {i}, {q:?}")
    }
    writeln!(
        out,
        "step {status}|0|{op}|{}.",
        fields
            .iter()
            .map(|(i, v)| format!("{i}={v}"))
            .collect::<Vec<_>>()
            .join(",")
    )
    .unwrap();
}
fn extensions(
    out: &mut std::fs::File,
    id: u64,
    validation: bool,
    available: &[u64],
    requested: &[u64],
    fail: bool,
) {
    use SurfacePlatform::*;
    let platform = [
        None,
        Some(Headless),
        Some(Xlib),
        Some(Wayland),
        Some(Android),
    ][id as usize];
    let provider = Provider(requested.iter().copied().map(name).collect());
    let result = plan(
        Entry {
            available: available.to_vec(),
            fail,
        },
        vk::API_VERSION_1_2,
        validation,
        platform,
        platform.is_none().then_some(&provider),
    );
    let mut q = vec![
        2,
        id,
        validation as u64,
        available.len() as u64,
        requested.len() as u64,
        99,
        99,
        99,
    ];
    q.extend_from_slice(available);
    q.extend_from_slice(requested);
    let base = q.len();
    let (op, mut fields) = match result {
        Ok(p) => {
            let mut expected = vec![
                (5, p.maintenance as u64),
                (6, p.extensions.len() as u64),
                (7, 0),
            ];
            for (i, &ext) in p.extensions.iter().enumerate() {
                expected.push((base + i, ext));
            }
            q.resize(base + p.extensions.len(), u64::MAX);
            (90, expected)
        }
        Err(e) if e.starts_with("enumerate Vulkan instance extensions:") => {
            (93, vec![(5, 0), (6, 0), (7, 0)])
        }
        Err(e) => {
            let missing = NAMES
                .iter()
                .find(|(_, name)| e.contains(name.to_str().unwrap()))
                .unwrap_or_else(|| panic!("{e}"))
                .0;
            q.resize(base + requested.len() + 5, u64::MAX);
            (92, vec![(5, 0), (6, 0), (7, missing)])
        }
    };
    fields.extend((1..base).filter(|i| !(5..8).contains(i)).map(|i| (i, q[i])));
    start(out, &q);
    step(out, &mut q, fail as u32, op, &fields);
}
#[test]
fn instance_inputs() {
    let out = &mut std::fs::File::create(std::env::var("GV_FLOW").unwrap()).unwrap();
    let min = vk::API_VERSION_1_1;
    let max = vk::make_api_version(0, 1, 3, 4095);
    for v in [
        0,
        1,
        vk::API_VERSION_1_0,
        min - 1,
        min,
        min + 1,
        vk::API_VERSION_1_2,
        vk::API_VERSION_1_3 - 1,
        vk::API_VERSION_1_3,
        vk::API_VERSION_1_3 + 1,
        max - 1,
        max,
        max + 1,
        u32::MAX,
    ] {
        for status in 0..=2 {
            LOADER.set((status, v));
            let (op, api) = match version() {
                Ok(api) => (90, api),
                Err(e) if e.starts_with("Vulkan 1.1 loader required") => (91, v),
                Err(e) if e.starts_with("query Vulkan loader version:") => (94, v),
                Err(e) if e.starts_with("Vulkan loader:") => (95, v),
                Err(e) => panic!("{e}"),
            };
            let mut q = [1, v as u64];
            start(out, &q);
            step(out, &mut q, status, op, &[(1, api as u64)]);
        }
        for engine in [false, true] {
            ENGINE.set(engine);
            for validation in [false, true] {
                let p = plan(
                    Entry {
                        available: vec![],
                        fail: true,
                    },
                    v,
                    validation,
                    None,
                    None,
                )
                .unwrap();
                let mut q = [
                    3,
                    v as u64,
                    validation as u64,
                    engine as u64,
                    99,
                    99,
                    99,
                    99,
                    99,
                    99,
                    99,
                ];
                start(out, &q);
                step(
                    out,
                    &mut q,
                    0,
                    90,
                    &p.app
                        .into_iter()
                        .enumerate()
                        .map(|(i, v)| (i + 4, v))
                        .collect::<Vec<_>>(),
                );
            }
        }
    }
    for validation in [false, true] {
        for platform in 1..=4 {
            for bits in 0..16 {
                let mut available = vec![8, OTHER, 8];
                for (i, x) in [1, platform + 1, 6, 7].into_iter().enumerate() {
                    if bits & (1 << i) != 0 {
                        available.push(x);
                    }
                }
                extensions(out, platform, validation, &available, &[], false);
            }
            extensions(out, platform, validation, &[], &[], true);
        }
        for requested in [
            &[][..],
            &[8],
            &[8, 8],
            &[9, 9, 10],
            &[OTHER, 9, OTHER, 8, 10, 8, 9],
            &[10, 9, OTHER, 8],
            &[8, OTHER, 9, 10, 9],
        ] {
            for bits in 0..16 {
                let available: Vec<_> = [8, 9, 10, OTHER]
                    .into_iter()
                    .enumerate()
                    .filter_map(|(i, x)| (bits & (1 << i) != 0).then_some(x))
                    .collect();
                extensions(out, 0, validation, &available, requested, false);
            }
            extensions(out, 0, validation, &[], requested, true);
        }
    }
}
