# Visibility, record placement and panes

The lead owns the nine paths in [coverage.csv](coverage.csv). All public
carriers come from the frozen [schema](../types.lsrk). The operations here
are the interface plan. Coverage records which paths have passed.

| Rust interface | K entry and owner |
|---|---|
| Solids::cull, Solids::cull_cell | g3_cull and g3_cull_cell validate registration and publish the positive cell width to the shape-order owner |
| ShapeOrder::install and Culling::install | g3_culling_install selects spatial culling and ordered bound registrations. g3_culling_accept consumes each opaque bound slot and extends the G3ShapeOrder span |
| ShapeOrder::models, Culling::models | g3_culling_models requests model bound registration only for spatial order |
| ShapeOrder::put for (), Culling::put | g3_shape_order_put and g3_culling_put select the bound and spatial-key request, including the stand-in exception when sockets are enabled |
| culling::put | g3_culling_commit compares sort, both words and payload identity, then requests records.set followed by bound_part when appropriate |
| Panes, PANES, Panes::VALUE | g3_panes_text and g3_panes_declare emit the shader suffix, phase, pipeline flags, shadow reads and lookup offsets for both static and moving modes |

An order owns the bound-slot span until its solids producer is released.
Renderer resources remain opaque. The caller lends the bound table and
translates requests to registrar and records callbacks. Keys and handles
are returned to K before publication. A repeated record with unchanged
sort, words and payload produces no writes. Panes reuse the caller's
pipeline table and append in sun order, single sided before double sided.
