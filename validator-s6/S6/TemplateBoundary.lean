import S6.TemplateTests

/-!
[observed] The S3 summary's frame map is not a byte/init reconstruction witness.
These counterexamples concern the information in FramesAgree, not behavior of
the checked IR; they do not exhibit an IR execution or a compiler defect.
-- @ref LLP 0002.003.001#8-the-s6-pilot — demonstrate why the completed bridge needs full frame effects.
-/
namespace S6.Pilot.TemplateBoundary
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000

private def a : EntryInput := {
  source := 4096, tokens := 0, refusals := 8192, scratch := 16384, frames := 32768,
  n := 2, tokenCapacity := 1 }
private def base : Config := {
  frame := ⟨"template_end",[],[],[]⟩, todo := [], callers := [],
  state := {mem := fun _ => 0, initialized := fun _ => true} }
private def changed : Config :=
  {base with state.mem := fun addr => if addr = 4 then 1 else 0}

/-- Two fully initialized scratch records have the same tracked depth, while
an `end` byte differs. No amount of replay of FramesAgree alone repairs this. -/
theorem depth_map_not_byte_equality :
    FramesAgree a 0 1 base (setDepth noDepths 0 0) ∧
    FramesAgree a 0 1 changed (setDepth noDepths 0 0) ∧ base.state.mem ≠ changed.state.mem := by
  have one (c : Config) (hi : ∀ j, j < 16 → c.state.initialized (BitVec.ofNat 64 j) = true)
      (depth : (readToken c.state.mem 0 0).start = 0) :
      FramesAgree a 0 1 c (setDepth noDepths 0 0) := by
    intro j d known
    by_cases hj : j = 0
    · subst j
      have hd : d = 0 := by simpa [setDepth] using known.symm
      subst d
      exact ⟨by decide,by simpa [Initialized,a] using hi,depth⟩
    · simp [setDepth,noDepths,hj] at known
  refine ⟨one base (by intros; rfl) (by rfl),one changed (by intros; rfl) (by decide),?_⟩
  intro same
  have bad := congrFun same 4
  change (0 : BitVec 8) = 1 at bad
  contradiction

/-- Unknown frame slots impose no initialized-bit equality at all. -/
theorem depth_map_not_init_equality :
    ∃ s t : Config, FramesAgree a 0 1 s noDepths ∧ FramesAgree a 0 1 t noDepths ∧
      s.state.mem = t.state.mem ∧ s.state.initialized ≠ t.state.initialized := by
  let t := {base with state.initialized := fun addr => addr != 0}
  refine ⟨base,t,noDepths_agree _ _ _ _,noDepths_agree _ _ _ _,rfl,?_⟩
  intro same
  have bad := congrFun same 0
  change true = false at bad
  contradiction

#print axioms depth_map_not_byte_equality
#print axioms depth_map_not_init_equality
end S6.Pilot.TemplateBoundary
