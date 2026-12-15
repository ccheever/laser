"""Vectors for the fields group: public ones from main.rs, private ones
from a probe appended to a scratch copy of the unmodified sources."""
dependencies = ["vendor/base/text", "lead/action_bits"]
native_cases = ["rows_limit"]
required = ["core_fields_update", "core_columns_write", "core_column_accept", "core_fields_encode",
            "core_fields_wire_size", "core_field_publish", "core_fields_word", "core_fields_string"]
required_calls = [("exact-sdui-host", "core_fields_update"), ("exact-core-engine", "core_fields_paint_position"),
                  ("exact-core-engine", "core_fields_authored_role"), ("exact-core-engine", "core_fields_heading"),
                  ("exact-core-engine", "core_fields_image_kind"), ("exact-core-plan", "core_field_role")]
dependents = ["exact-core-engine"]
focus_keys = {
    "columns": ["values", "sets", "set_edges", "records"],
    "properties": ["records", "record_edges", "wire_edges"],
    "display": ["navigation", "border", "unsets", "authored", "roles", "publish", "records", "display_edges"],
}


def prepare(rust, group, generated, run):
    import shutil
    from pathlib import Path
    base = rust / "engine/core"
    shutil.copytree(base / "src", "probe")
    shutil.copyfile(group / "oracle/probe.rs", "probe/k_probe.rs")
    with Path("probe/scene_delta_properties.rs").open("a") as f:
        f.write('\n#[path = "k_probe.rs"]\npub(crate) mod k_probe;\n')
    with Path("probe/scene_delta.rs").open("a") as f:
        f.write("\npub(crate) fn k_collect() { properties::k_probe::collect() }\n")
    with Path("probe/lib.rs").open("a") as f:
        f.write("\nextern crate std; fn main() { scene_delta::k_collect(); }\n")
    run("env", "OUT_DIR=" + str(generated), "rustc", "--edition", "2021", "-O", "-Cpanic=abort",
        "-Cdebug-assertions=no", "-Awarnings", "probe/lib.rs", "-o", "probe-fields")
    run("./probe-fields")
