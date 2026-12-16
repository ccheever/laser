# K sources

Implementation files copied byte for byte from the Exact3 ports at 2cd2451f3.
Directories filesystem, grants (including its own transitive vendor tree),
trust and api map to ../filesystem, ../grants, ../trust and ./api relative
to the toolchain root. Base files are from ../base/snapshot/006. Keep
the modules independent. Only link what a group actually uses. The API
order is types, json, writer, names, schema, unicode, update, android_sdk,
core, release, cohort, toolchain. Keep this tree separate from api/ itself.

The grants order file and its transitive text module now both use
snapshot 006 at the path published by grants.

The release verifier uses crypto/sha512.lsrk byte for byte from
../data/crypto at 3b5476346. oracle/source.py joins it with the
unchanged trust/field and trust/ed25519 in that order as trust_verify.
The group and aggregate evidence include the hash of that module.

The signing threshold uses crypto/sha256.lsrk from ../data/crypto
at 49a000de2. The private role_support module supplies the standard
UTF-8 and compression interfaces using K base. It joins base/digest,
trust/lib, trust/origin, crypto/sha256, trust/parse, trust/serialize
and trust/threshold, and imports trust_verify. When linked, the
transport and storage callers import their URL and digest functions
from this module. The original files are byte-identical.

The filesystem copy was refreshed from 7ed7c602a. It includes the
updated traversal, order, API tests and the port's own vendor/base modules,
all byte-identical to base snapshot 006. Its Windows entry points
remain unimplemented in the upstream port.
The latest protocol passes a Darwin flag and introduces requests
21 and 22 for opening and closing directory streams. These sources
remain separate from toolchain's own filesystem drivers. Compiler
reductions under repro are outside the published build order.

The archive reader uses types, message, inflate and deflate from
../game/asset-bake at 7ed7c602a. The four files are byte-identical.
The join provides private bit and Huffman helpers. The public zlib
reader expects an exact length and a different header and trailer.

## Trust inputs at integration 6af607bf61

The trust snapshot includes tests.lsrk and verify.lsrk from the tree
at 31a620780c. Neither file enters a toolchain build. The staging
recipe creates trust_verify.lsrk from crypto/sha512.lsrk,
trust/field.lsrk and trust/ed25519.lsrk. All three match upstream.
The owner has since added a field test and a stage-two request check.
Refresh the two unused files before taking a dependency on either.
Transport's saved input lists include both snapshot files.
