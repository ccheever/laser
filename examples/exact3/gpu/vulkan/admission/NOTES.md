## For the lead

In oracle/combined.py, combine strips each sibling import and ignores the
import block returned by seams.stage(S). Preserve the requested imports for
staged modules alongside shared.lsrk and native_result.lsrk. Specifically
the pass and snapshot replacements need these names once they can be
used both independently and inside the aggregate.

    from "pass_bindings.lsrk" import GvPassBinding, gv_pass_bindings_find, gv_pass_bindings_store, gv_pass_bindings_rebind
    from "format_properties.lsrk" import GvFormatSnapshot, gv_format_properties_find, gv_format_properties_store, gv_format_properties_allows

No frozen record change requested. In the meantime the snapshot ABI stores
the twelve fields in GvFormatSnapshot order. Pass entries use a private K
arena. Keep the existing single copies of core conversions, device/types,
manifest SHA helpers and base 006 radix ahead of admission.

For the live path, the queue must supply successive validated commands
with object and shader generation references, layout and group rows,
surface or offscreen dimensions, and a context lease. The current native
prefix ABI is frame-scoped. It borrows already resolved data. A live
validator and shared owner lifetime are needed to replace that boundary.
Resource fields in src/resources.rs at lines 512, 526 and 561 still type
minimums as BTreeMap<(u32,u32),u64>. Switch these to the pipeline's sorted
triples span when the object owner consumes the admission output. The
root overlay can reuse oracle/adapter/limits.in and image.in together
with the staging in oracle/integrated.py. The pipeline.in fragment is
used for differential inputs only.
