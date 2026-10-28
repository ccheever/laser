import S6.LexSpans.AttrLoopJoint
import Validator.Showcase.LexerCore.RootStructural.Attributes

/-!
[inferred] The real three IR range setup segments capture count before the
source range executes. The resulting proof retains all actual source locals.
-- @ref LLP 0002.003.001#8-the-s6-pilot — successful-line clear setup composition.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Structural
open Hoare Hoare.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem attr_yes_source_joint (view : RootView a c scope state count)
    (stack : IndentStack a c a.scratch count paid) :
    ∃ t final, Checked lexerS3 a attrYes c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Keeps keep c t ∧
      RootView a t final state count ∧ IndentStack a t a.scratch count paid ∧
      ScanLine.Prefix fullLayouts fullProgram [.forRange "j" (.num .size 0) (.var "count") clearLevelSource] scope .normal final ∧ CopyRest scope final := by
  have live := view.ir.2.1
  have buffers := view.ir.1
  have cap := stack.2.1
  have inputs : Inputs c [("count@5214",u64 count)] := by
    intro nv member; cases List.mem_singleton.mp member
    exact view.ir.2.2.2.2.1 _ (by simp)
  let d1 := {c with todo := .stmt (right attrYes) :: c.todo}
  obtain ⟨m1,h1,l1,e1,a1,k1⟩ := pure_checked a (left attrYes) d1 keep (Split.live_todo live _)
    keep_params inputs (setup1_exec count)
  have b1 := root_buffers_after buffers e1.1 e1.2.2.2.2.2.1 h1.immutable
  have i1 : Inputs m1 (setupEnv1 count) := by
    intro nv hn
    apply a1
    simp only [setupEnv1,setupEnv0,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at hn
    rcases hn with (rfl | rfl) | rfl
    all_goals simp [setupEnv1,setupEnv0,sym_read_cons]
  let d2 := {m1 with todo := .stmt (right (right attrYes)) :: c.todo}
  obtain ⟨m2,h2,l2,e2,a2,k2⟩ := pure_checked a (left (right attrYes)) d2 keep (Split.live_todo l1 _)
    keep_params i1 (setup2_exec count)
  have b2 := root_buffers_after b1 e2.1 e2.2.2.2.2.2.1 h2.immutable
  have i2 : Inputs m2 (setupEnv2 count) := by
    intro nv hn
    apply a2
    simp only [setupEnv2,setupEnv1,setupEnv0,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at hn
    rcases hn with rfl | (rfl | rfl) | rfl
    all_goals simp [setupEnv2,setupEnv1,setupEnv0,sym_read_cons]
  let d3 := {m2 with todo := .stmt attrLoop :: c.todo}
  obtain ⟨m3,h3,l3,e3,a3,k3⟩ := pure_checked a (left (right (right attrYes))) d3 keep (Split.live_todo l2 _)
    keep_params i2 (setup3_exec count)
  have b3 := root_buffers_after b2 e3.1 e3.2.2.2.2.2.1 h3.immutable
  have i3 : Inputs m3 (headerEnv 0 count) := by
    intro nv hn
    apply a3
    simp only [headerEnv,List.mem_cons,List.not_mem_nil,or_false] at hn
    rcases hn with rfl | rfl | rfl
    all_goals simp [setupEnv3,setupEnv2,setupEnv1,setupEnv0,sym_read_cons]
  let d4 := {m3 with todo := c.todo}
  have v1 := (view.with_todo (todo := d1.todo)).scalar_ir h1 e1 k1
  have v2 := (v1.with_todo (todo := d2.todo)).scalar_ir h2 e2 k2
  have v3 := (v2.with_todo (todo := d3.todo)).scalar_ir h3 e3 k3
  have epure : Effect LaserFragment.fn_935 c m3 (fun _ => False) := e1.trans (e2.trans e3)
  have stack3 := stack_after_attrs buffers (epure.weaken (fun _ h => False.elim h)) stack
  obtain ⟨t,final,h4,path4,v4,s4,k4,sourcePath,roots⟩ := attr_loop_source_joint (v3.with_todo (todo := d4.todo)) stack3 i3
  have e4 : Effect LaserFragment.fn_935 d4 t (rootWrites a) := path4.effect
  have all := checked_seq h1 (checked_seq h2 (checked_seq h3 h4))
  refine ⟨t,final,?_,(e1.weaken (fun _ h => False.elim h)).trans
    ((e2.weaken (fun _ h => False.elim h)).trans ((e3.weaken (fun _ h => False.elim h)).trans e4)),
    k1.trans (k2.trans (k3.trans k4)),v4,s4,sourcePath,roots⟩
  rw [attrYes_shape]
  exact all


#print axioms attr_yes_source_joint
end S6.LexSpans
