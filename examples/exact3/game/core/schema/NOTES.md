# Schema join

Use the lead's base/join once. Schema uses fixed-width ids and offsets.
The schema freezes a first tracked list, ordered saved, resource, content
and capability slots, list bases and list owners. Descriptor storage
and workspace must remain separate until publication.

## For the lead

The base join already contains GDSip. If another group needs game/data
codec or shape, put the GDReader declaration from schema/reader.lsrk
and the unchanged schema/vendor/game/data/{codec,shape}.lsrk after
vendor/game/data/digest.lsrk in base/join and remove the three paths
from schema/join together. No frozen Gc type change is needed.
