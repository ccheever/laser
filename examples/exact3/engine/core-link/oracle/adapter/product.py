"""Replace both emitter decisions, including all bit and string assembly."""
def product(lib):
    a=lib.index('    let has_components =')
    b=lib.index('    // The keyed regions',a)
    lib=lib[:a]+'''    let has_components = !p.component_defs.is_empty();
    let facts=bridge::product::masks(p,&admission.used,host,with_images,clipboard_writer,
        plan_uses_host_commands(p),plan_uses_element_scroll(p));
    let masks=bridge::ffi::cl_masks(&facts).unwrap();
    let rows=(masks>>32) as u32;
'''+lib[b:]
    a=lib.index('    let mut data = "None"')
    b=lib.index('    let failures =',a)
    lib=lib[:a]+'''    let data_facts=bridge::product::data(p,&admission.used,terminal_surface);
    let mut buf=[0;256];
    let len=bridge::ffi::cl_data(&data_facts,&mut buf).unwrap();
    let data=std::str::from_utf8(&buf[..len as usize]).unwrap();
'''+lib[b:]
    a=lib.index('    let mut property_mask = choices')
    b=lib.index('    writeln!(',a)
    return lib[:a]+'    let property_mask=masks as u32;\n'+lib[b:]
