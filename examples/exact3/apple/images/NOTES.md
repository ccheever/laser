# Apple images

## For the lead

The native images consumer needs a scoped borrow of the shared
`Session<CoreEngine>` with the concrete captured callback and loader.
The snapshot consumer also needs a borrowed `exact_scene_images::Snapshot`
from the same producer that walked the tables. Both references are used
by existing Rust callers across the shared exports. The public Apple
target record already describes revision, node and generation. Numeric
target fields do not identify a particular live producer or callback.
Please publish the typed borrow interfaces when these providers are
available. The production path still uses the Rust providers.
