# Archive limits

From the crate root with RUST_TREE set, run the following commands.

```sh
grep -nE 'MetalStageSlots|PipelineDesc|BTreeMap<Seal|Retained<MTL' "$RUST_TREE/gpu/metal/src/archive.rs"
grep -nE 'rewrite_frames|register_shaders|decode_metal_manifest|manifest::variant' "$RUST_TREE"/gpu/metal/examples/*.rs
grep -nE '^pub fn .*([Pp]ipeline[Dd]esc|MetalStageSlots|BakedMetalVariant)' vendor/{device,manifest}/*.lsrk
grep -nE '^pub fn .*sha256|^fn .*compress' vendor/base/007/digest.lsrk
```

The native collection still owns retained pipeline descriptors, typed
layout and shader inputs and staging. No shared typed descriptor or
persistent variant loan for building the ordered archive is present.
The three fixture examples depend on baking or loading that variant and
registering it on the real Metal device. See ../NEEDS.md.

The former contiguous-size limit is resolved. See the wide archive
check in README.md. The base digest file stays byte-identical.
