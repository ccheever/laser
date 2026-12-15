"""Install only in the scratch copy. Require exact spans in the pinned source."""
from pathlib import Path


def install_surface(src, replace_between):
    path = src / "surface_js.rs"
    code = path.read_text()

    def edit(old, new, n=1):
        nonlocal code
        assert code.count(old) == n, (old, code.count(old))
        code = code.replace(old, new)

    def span(first, end, new):
        nonlocal code
        code = replace_between(code, first, end, new)

    span("    val.as_f64()\n        .filter", "fn get_or_create_listener_array(", """
    let mut value=[0];
    ffi::tui_surface_mount(val.as_f64()?,&mut value).unwrap().then_some(value[0])
}""")
    edit("unwrap_or(0.0) as u32;", "unwrap_or(0.0);", 2)
    span("            let format = match fmt_str", "            if staging {",
         "            let frame=pixel_fields(vm,width,height,data,[fmt_str,mode_str,fit_str])?;")
    edit(".max(0.0) as usize;", ";", 2)
    edit("let frame = CellFrame::new(cols, rows, data).map_err(|e| make_err(vm, &e))?;",
         "let frame=cell_fields(vm,cols,rows,data)?;")
    code += "\n" + Path("surface/oracle/adapter/frames.rs").read_text()
    path.write_text(code)
