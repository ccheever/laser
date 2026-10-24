import Validator.Showcase.FragmentV1

/-!
[observed] Source: sc-fraglex/showcase/lexer/fragment/scan.lsr, declaration
c345409adc67 (read-only sibling worktree, 2026-10-24):

    fn at(b: []u8, i: size) -> u8 {
      if i < b.len() { b[i] } else { 0 }
    }

[inferred] The constructor term below scalarizes the result into `$byte`.
The access fact names exactly the field/range checked by `load`; it is an
obligation from this branch, not an unverified evaluator assumption.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — readable source/IR gap.
-/
namespace Validator.Showcase.FragmentV1.Example

def atFunction : Function := {
  name := "at"
  declarationId := "c345409adc67"
  locals := [⟨"i", .int .w64 .unsigned .size, "i"⟩,
             ⟨"$byte", .int .w8 .unsigned, "$byte"⟩]
  params := [.buffer ⟨"b", "u8", false⟩, .value "i"]
  results := [.int .w8 .unsigned]
  body := .ite .skip (.binary .lt .unsigned (.local "i") (.len "b"))
    (.seq
      (.load "$byte" "b" (.local "i") "value"
        (.fact "at.true-branch: i < b.len()" .source ⟨"scan.lsr", 32, 5, []⟩))
      (.ret [.local "$byte"]))
    (.ret [.lit (.bits .w8 0)])
}

end Validator.Showcase.FragmentV1.Example
