    let apple = workspace.join("apple");
    let development = workspace.join("apple/development");
    let api = workspace.join("engine/api");
    let manifest = canvas_bytes(|dst| crate::ffi::at_canvas_shim(
        data.as_os_str().as_encoded_bytes(), package.as_bytes(),
        apple.as_os_str().as_encoded_bytes(), development.as_os_str().as_encoded_bytes(),
        api.as_os_str().as_encoded_bytes(), patches.as_bytes(), kind.calls(), dst));
    let link = canvas_bytes(|dst| crate::ffi::at_canvas_link(source.as_bytes(), has_undrawn, dst));
