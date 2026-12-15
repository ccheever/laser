// The first census test ordinarily bypasses the modes module. Re-run its
// unmodified body with a local import that supplies its actual loop bound
// and unset decisions. The regular libtest module is untouched.
include!("mode_census_tests.rs");

mod exact_plan_kernel_helpers {
    pub mod bridge {
        use crate::{mode_facts::axes, plan::Plan};
        use ::exact_plan_kernel_helpers::bridge as reference;
        pub use ::exact_plan_kernel_helpers::bridge::{
            role_overrides, set_binding_style, set_tuple,
        };
        use exact_kernel_style::StyleId;
        use exact_plan::Value;
        use std::io::Write;

        fn save(line: String) {
            let file = std::path::PathBuf::from(std::env::var_os("EXACT_MODE_PINS_OUT").unwrap())
                .join("shape.tsv");
            let mut out = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(file)
                .unwrap();
            writeln!(out, "{line}").unwrap();
        }

        pub fn tuples(p: &Plan) -> u32 {
            let expected = reference::tuples(p);
            let data = axes(p);
            let hex: String = data.iter().map(|b| format!("{b:02x}")).collect();
            save(format!("kh_tuples\tx{hex}\tn{expected}"));
            let actual = super::super::count(&data, expected);
            assert_eq!(actual, expected);
            actual
        }

        pub fn unsets(id: u16, v: &Value) -> bool {
            let unset = reference::unsets(id, v);
            let request = if unset {
                0
            } else if id == StyleId::Rotate as u16 {
                StyleId::RotateAxis as u32 + 1
            } else {
                u32::from(id) + 1
            };
            save(format!(
                "web_mode_read\tn{id}\tn{}\tn0\tn{request}",
                u32::from(unset)
            ));
            let actual = super::super::first_request(id.into(), unset.into(), request);
            assert_eq!(actual, request);
            actual == 0
        }
    }
}
