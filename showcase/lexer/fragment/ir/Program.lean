import F0000
import F0001
import F0002
import F0003
import F0004
import F0005
import F0006
import F0007
import F0008
import F0009
import F0010
import F0011
import F0012
import F0013
import F0014
import F0015
import F0016Z
import F0017Z

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — caller scratch and LF padding
open Validator.Showcase.FragmentV1
namespace LaserFragment
def program : Program := {
 provenance := {
   format := "fragment-v1",
   sourceRevision := "sha256:3ae83a6aeadd0c5ecc810ba6cc7704646a5a1cd94069e705a62c80f1e33d27cc",
   semanticsHash := "sha256:8185a9d881ca27a138f1dafffba8d9cf01d7d9df4cd2a056dbad32fa686d0cf0",
   relationHash := "sha256:05b85157170539fa1ed8640f60bc726eb4fd0e8ca1054e915cb327117595c79d",
   primitiveIdentities := [],
   elaborations := ["eager predicate expansion", "record scalarization", "scalar Option", "structured control preparation", "machine ranges", "threshold digit pool: numeric digits/default 0, explicit ASCII +48", "scratch binding: two caller partitions; S3 frameBytes parameter remains 0", "lanes unpinned: no bridge supplied"] }
 layouts := [⟨"Level", 16, 8, [⟨"indent", 0, (.int .w64 .unsigned .size)⟩, ⟨"attributes", 8, .bool⟩]⟩, ⟨"Refusal", 12, 4, [⟨"id", 0, (.int .w32 .unsigned .machine)⟩, ⟨"line", 4, (.int .w32 .unsigned .machine)⟩, ⟨"col", 8, (.int .w32 .unsigned .machine)⟩]⟩, ⟨"Token", 16, 4, [⟨"start", 0, (.int .w32 .unsigned .machine)⟩, ⟨"end", 4, (.int .w32 .unsigned .machine)⟩, ⟨"line", 8, (.int .w32 .unsigned .machine)⟩, ⟨"col_kind", 12, (.int .w32 .unsigned .machine)⟩]⟩, ⟨"u8", 1, 1, [⟨"value", 0, (.int .w8 .unsigned .machine)⟩]⟩]
 constants := [⟨"$threshold", [1, 7, 9, 7, 6, 9, 3, 1, 3, 4, 8, 6, 2, 3, 1, 5, 8, 0, 7, 9, 3, 7, 2, 8, 9, 7, 1, 4, 0, 5, 3, 0, 3, 4, 1, 5, 0, 7, 9, 9, 3, 4, 1, 3, 2, 7, 1, 0, 0, 3, 7, 8, 2, 6, 9, 3, 6, 1, 7, 3, 7, 7, 8, 9, 8, 0, 4, 4, 4, 9, 6, 8, 2, 9, 2, 7, 6, 4, 7, 5, 0, 9, 4, 6, 6, 4, 9, 0, 1, 7, 9, 7, 7, 5, 8, 7, 2, 0, 7, 0, 9, 6, 3, 3, 0, 2, 8, 6, 4, 1, 6, 6, 9, 2, 8, 8, 7, 9, 1, 0, 9, 4, 6, 5, 5, 5, 5, 4, 7, 8, 5, 1, 9, 4, 0, 4, 0, 2, 6, 3, 0, 6, 5, 7, 4, 8, 8, 6, 7, 1, 5, 0, 5, 8, 2, 0, 6, 8, 1, 9, 0, 8, 9, 0, 2, 0, 0, 0, 7, 0, 8, 3, 8, 3, 6, 7, 6, 2, 7, 3, 8, 5, 4, 8, 4, 5, 8, 1, 7, 7, 1, 1, 5, 3, 1, 7, 6, 4, 4, 7, 5, 7, 3, 0, 2, 7, 0, 0, 6, 9, 8, 5, 5, 5, 7, 1, 3, 6, 6, 9, 5, 9, 6, 2, 2, 8, 4, 2, 9, 1, 4, 8, 1, 9, 8, 6, 0, 8, 3, 4, 9, 3, 6, 4, 7, 5, 2, 9, 2, 7, 1, 9, 0, 7, 4, 1, 6, 8, 4, 4, 4, 3, 6, 5, 5, 1, 0, 7, 0, 4, 3, 4, 2, 7, 1, 1, 5, 5, 9, 6, 9, 9, 5, 0, 8, 0, 9, 3, 0, 4, 2, 8, 8, 0, 1, 7, 7, 9, 0, 4, 1, 7, 4, 4, 9, 7, 7, 9, 2], 1⟩]
 functions := [fn_950, fn_942, fn_944, fn_939, fn_940, fn_948, fn_933, fn_943, fn_945, fn_949, fn_937, fn_938, fn_946, fn_947, fn_941, fn_951, fn_934, fn_935]
 entry := { function := "lex_spans", source := "b", logicalLength := "n@4773", tokens := "toks", tokenCapacity := "tok_cap@4807", refusals := "refs", levels := "levels", saved := "saved", frameArea := "$frames", frameBytes := 0, frameAlignment := 8, maxInput := 16777214, paddingBytes := 64, paddingByte := 10, levelCount := 5793, levelStride := 16 }
}
end LaserFragment
