import Validator.Showcase.LexerCore.RootStructural.AttributeLoop

/-! [inferred] The success branch's conditional and loop setup are checked as written.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — first/second classification controls only attribute writes.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
open Hoare Hoare.Symbolic
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {c : Config}

theorem loop_checked (a : EntryInput) (c : Config) (count : Nat) (cap : count ≤ 5793)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (inputs : Inputs c (headerEnv 0 count)) :
    ∃ t, Checked lexerS3 a attrLoop c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (AttrWrites a) ∧ Keeps keep c t := by
  obtain ⟨t,path,keeps,todo⟩ := loop_path a count cap count c 0 none (by omega) (by omega)
    live buffers inputs (Or.inl rfl)
  have enter := step_while lexerS3 c attrLoopPrep attrBody attrLoopCond attrAnn
  refine ⟨t,?_,path.effect,keeps⟩
  refine ⟨path.count+1,.normal ?_ todo path.effect.2.1,?_,path.immutable⟩
  · rw [attrLoop_shape]
    exact .cons enter path.steps
  · rw [attrLoop_shape,AccessSafe,enter]
    exact ⟨Or.inl rfl,path.safe⟩

def setupEnv0 (count : Nat) : Env := [("count@5214",u64 count)]
def setupEnv1 (count : Nat) : Env := [("$rangeEnd305",u64 count),("$rangeStart304",u64 0)] ++ setupEnv0 count
def setupEnv2 (count : Nat) : Env := ("j@8550",u64 0)::setupEnv1 count
def setupEnv3 (count : Nat) : Env := ("$rangeCursor306",u64 0)::setupEnv2 count

theorem setup1_exec (count : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (setupEnv0 count) (left attrYes) =
      .ok (setupEnv1 count,none) := by
  simp [setupEnv0,setupEnv1,attrYes,attributes,success,recovery,right,left,afterSnapshot,lineTail,body,outer,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,Symbolic.exec,Symbolic.eval,Symbolic.read,
    keep,u64,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  rfl

theorem setup2_exec (count : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (setupEnv1 count) (left (right attrYes)) =
      .ok (setupEnv2 count,none) := by
  simp [setupEnv1,setupEnv2,setupEnv0,attrYes,attributes,success,recovery,right,left,afterSnapshot,lineTail,body,outer,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,Symbolic.exec,Symbolic.eval,Symbolic.read,
    keep,u64,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  rfl

theorem setup3_exec (count : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (setupEnv2 count) (left (right (right attrYes))) =
      .ok (setupEnv3 count,none) := by
  simp [setupEnv1,setupEnv2,setupEnv3,setupEnv0,attrYes,attributes,success,recovery,right,left,afterSnapshot,lineTail,body,outer,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,Symbolic.exec,Symbolic.eval,Symbolic.read,
    keep,u64,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  rfl

theorem attr_yes_checked (a : EntryInput) (c : Config) (count : Nat) (cap : count ≤ 5793)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (inputs : Inputs c [("count@5214",u64 count)]) :
    ∃ t, Checked lexerS3 a attrYes c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (AttrWrites a) ∧ Keeps keep c t := by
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
  obtain ⟨t,h4,e4,k4⟩ := loop_checked a d4 count cap (Split.live_todo l3 _) b3 i3
  have all := checked_seq h1 (checked_seq h2 (checked_seq h3 h4))
  refine ⟨t,?_,(e1.weaken (fun _ h => False.elim h)).trans
    ((e2.weaken (fun _ h => False.elim h)).trans ((e3.weaken (fun _ h => False.elim h)).trans e4)),
    k1.trans (k2.trans (k3.trans k4))⟩
  rw [attrYes_shape]
  exact all

theorem attribute_condition_exec (first second : Nat) :
    ∃ env' flag, Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths
      [("s@5117.first",u32 first),("s@5117.second",u32 second)] attrPrep = .ok (env',none) ∧
      Symbolic.eval env' Symbolic.noLengths attrCond = .ok (.bool flag) := by
  by_cases ef : BitVec.ofNat 32 first = (1 : BitVec 32)
  all_goals by_cases es : BitVec.ofNat 32 second = (33 : BitVec 32)
  all_goals
    simp [attrPrep,attrCond,attributes,success,recovery,right,left,afterSnapshot,lineTail,body,outer,
      LaserFragment.fn_935,LaserFragment.stmt_935_0,Symbolic.exec,Symbolic.eval,Symbolic.read,
      keep,u32,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
      CoreRules.unsigned_eq,ef,es,Value.asBool,BEq.beq,instBEqWidth.beq,Width.bits]
  all_goals simp_all [Symbolic.read,Option.toExcept]

theorem attributes_checked (a : EntryInput) (c : Config) (s : LexState) (count : Nat)
    (cap : count ≤ 5793) (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (inputs : Inputs c (s.values "s@5117" ++ [("count@5214",u64 count)])) :
    ∃ t, Checked lexerS3 a attributes c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (AttrWrites a) ∧ Keeps keep c t := by
  have start : Inputs c [("s@5117.first",u32 s.first),("s@5117.second",u32 s.second)] := by
    intro nv hn
    simp only [List.mem_cons,List.not_mem_nil,or_false] at hn
    rcases hn with rfl | rfl
    all_goals exact inputs _ (by simp [LexState.values])
  obtain ⟨env,flag,run,test⟩ := attribute_condition_exec s.first s.second
  let d := {c with todo := .branch attrCond attrYes .skip :: c.todo}
  obtain ⟨m,hp,mlive,meffect,agree,mkeep⟩ := pure_checked a attrPrep d keep (Split.live_todo live _)
    keep_params start run
  have realTest : evalBool m.frame m.state attrCond = .ok flag := by
    unfold evalBool
    rw [Symbolic.eval_sound agree (Symbolic.noLengths_sound _ _) attrCond _ test]
    rfl
  let next := {m with todo := c.todo}
  have mbuffers := root_buffers_after buffers meffect.1 meffect.2.2.2.2.2.1 hp.immutable
  have mcount : Inputs next [("count@5214",u64 count)] := by
    intro nv hn
    have eq := List.mem_singleton.mp hn
    subst nv
    exact (mkeep "count@5214" (by simp [keep])).trans (inputs ("count@5214",u64 count) (by simp))
  have branch : ∃ t, Checked lexerS3 a (if flag then attrYes else .skip) next .normal [] t ∧
      Effect LaserFragment.fn_935 next t (AttrWrites a) ∧ Keeps keep next t := by
    cases flag
    · exact ⟨next,checked_skip lexerS3 a next,
        ((Split.effect_refl (Split.live_todo mlive _) : Effect LaserFragment.fn_935 next next (AttrWrites a) [])),Keeps.refl _ _⟩
    · exact attr_yes_checked a next count cap (Split.live_todo mlive _) mbuffers mcount
  obtain ⟨t,hb,beffect,bkeep⟩ := branch
  refine ⟨t,?_,(meffect.weaken (fun _ h => False.elim h)).trans beffect,mkeep.trans bkeep⟩
  rw [attributes_shape]
  exact checked_ite attrCond hp realTest hb

#print axioms attributes_checked
#print axioms attr_yes_checked
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
