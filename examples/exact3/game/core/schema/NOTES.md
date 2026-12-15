# Schema join

Use the lead's base/join once. Schema uses fixed-width ids and offsets.
The schema freezes a first tracked list, ordered saved, resource, content
and capability slots, list bases and list owners. Descriptor storage
and workspace must remain separate until publication.

The production join consumes GDReader, gd_shape_decode and codec operations
from delivery, which precedes schema. Do not add a second copy.
