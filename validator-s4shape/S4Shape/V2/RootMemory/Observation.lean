import S4Shape.V2.RootMemory.Frozen
import S4Shape.V2.RootMemory.Records
import Validator.Lower.Placement
import Validator.Showcase.LexerCore.Rules.Immutable

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive checked observation equality from public bytes and returned counts.
namespace S4Shape.V2.RootMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
set_option maxHeartbeats 400000
set_option backward.isDefEq.respectTransparency false

def tokenRegion (a : EntryInput) : Region :=
  ⟨"toks", .tokens, a.tokens, a.tokenCapacity*16, 4, true⟩
def refusalRegion (a : EntryInput) : Region :=
  ⟨"refs", .refusals, a.refusals, 20*12, 4, true⟩

theorem token_member (a : EntryInput) : tokenRegion a ∈ entryRegions lexerS3 a := by
  change tokenRegion a ∈ [_, tokenRegion a, _, _, _, _, _] ++ _
  simp

theorem refusal_member (a : EntryInput) : refusalRegion a ∈ entryRegions lexerS3 a := by
  change refusalRegion a ∈ [_, _, refusalRegion a, _, _, _, _] ++ _
  simp

theorem public_offset (member : r ∈ entryRegions lexerS3 a)
    (role : r.role ≠ .frames) (name : r.name ≠ "$image") (nowrap : r.NoWrap)
    (i : Nat) (bound : i < r.bytes) : Public a (r.base + BitVec.ofNat 64 i) :=
  ⟨r, member, role, name, region_offset_contains r nowrap i bound⟩

theorem read_field_equal (member : r ∈ entryRegions lexerS3 a)
    (role : r.role ≠ .frames) (name : r.name ≠ "$image") (nowrap : r.NoWrap)
    (same : PublicEqual (Public a) c d) (offset field : Nat)
    (bound : offset + field + 4 ≤ r.bytes) :
    c.state.mem.readLE (r.base + BitVec.ofNat 64 offset + BitVec.ofNat 64 field) 4 =
      d.state.mem.readLE (r.base + BitVec.ofNat 64 offset + BitVec.ofNat 64 field) 4 := by
  apply Lower.readLE_congr
  intro j hj
  have visible := public_offset member role name nowrap (offset+field+j) (by omega)
  have equal := (same _ visible).1
  simpa only [BitVec.ofNat_add, BitVec.add_assoc] using equal

theorem token_equal (contract : InputContract lexerS3 a m)
    (same : PublicEqual (Public a) c d) (i : Nat) (bound : i < a.tokenCapacity) :
    readToken c.state.mem a.tokens i = readToken d.state.mem a.tokens i := by
  have nowrap := (contract.2.2.2.2.2.2.1 _ (token_member a)).1
  apply token_of_fields
  intro field fit
  exact read_field_equal (r := tokenRegion a) (token_member a) (by simp [tokenRegion])
    (by simp [tokenRegion]) nowrap same (16*i) field (by dsimp [tokenRegion]; omega)

theorem refusal_equal (contract : InputContract lexerS3 a m)
    (same : PublicEqual (Public a) c d) (i : Nat) (bound : i < 20) :
    readRefusal c.state.mem a.refusals i = readRefusal d.state.mem a.refusals i := by
  have nowrap := (contract.2.2.2.2.2.2.1 _ (refusal_member a)).1
  apply refusal_of_fields
  intro field fit
  exact read_field_equal (r := refusalRegion a) (refusal_member a) (by simp [refusalRegion])
    (by simp [refusalRegion]) nowrap same (12*i) field (by dsimp [refusalRegion]; omega)

theorem checked_observation_equal (contract : InputContract lexerS3 af m)
    (caller : FragmentV1Machine.SameCaller lexerS3 af av beforeF beforeV)
    (same : PublicEqual (Public af) c d)
    (ntok nref consumed : Nat) (o p : Observation)
    (observedF : observeChecked af c.state.mem c.state.initialized ntok nref consumed = some o)
    (observedV : observeChecked av d.state.mem d.state.initialized ntok nref consumed = some p) :
    o = p := by
  unfold observeChecked at observedF observedV
  split at observedF
  · rename_i bounds
    simp only [Bool.and_eq_true, decide_eq_true_eq] at bounds
    have fit : ntok ≤ af.tokenCapacity ∧ nref ≤ 20 ∧ consumed ≤ af.n :=
      ⟨bounds.1.1.1, bounds.1.1.2, bounds.1.2⟩
    split at observedV
    · have of := Option.some.inj observedF
      have ov := Option.some.inj observedV
      rw [← of, ← ov]
      have base : observe av d.state.mem ntok nref consumed = observe af d.state.mem ntok nref consumed := by
        simp only [observe, ← caller.2.1, ← caller.2.2.1]
      rw [base]
      exact observation_congr af c.state.mem d.state.mem ntok nref consumed
        (fun _ i hi => token_equal contract same i (by omega))
        (fun _ i hi => refusal_equal contract same i (by omega))
    · contradiction
  · contradiction

theorem result_observation_equal (contract : InputContract lexerS3 af m)
    (caller : FragmentV1Machine.SameCaller lexerS3 af av beforeF beforeV)
    (r s : Result) (same : PublicEqual (Public af) r.config s.config)
    (returns : r.outcome = s.outcome) (o p : Observation)
    (observedF : observeResult af r = some o) (observedV : observeResult av s = some p) :
    o = p := by
  unfold observeResult at observedF observedV
  rw [← returns] at observedV
  split at observedF
  · rename_i ntok nref consumed returned
    simp only [returned] at observedV
    exact checked_observation_equal contract caller same _ _ _ _ _ observedF observedV
  · contradiction

#print axioms checked_observation_equal
#print axioms result_observation_equal
end S4Shape.V2.RootMemory
