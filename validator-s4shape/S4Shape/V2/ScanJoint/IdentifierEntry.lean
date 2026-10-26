import S4Shape.V2.ScanJoint.IdentifierCode
import S4Shape.V2.ScanJoint.Loaded
import S4Shape.V2.ScanJoint.Column

-- @ref LLP 0002.003#118-s4-the-route — enter the identifier/vendor route from the proved paired source load with both begin captures initialized.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (Sync BodyPoint LoadedPoint Path)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem state_formal (current : LexState) (nv : Name × Value)
    (member : nv ∈ current.values "s@1319") :
    nv.1 ∈ LaserFragment.fn_934.params.flatMap paramNames := by
  simp only [LexState.values,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp [Scan.scan_params]

theorem frozen_state_inputs (sync : Sync o f v current cursor) :
    Inputs f (current.values "s@1319" ++ [("i@1393",u64 cursor)]) :=
  sync.frozenInv.2.2.2.2.2.2.2.2.2.2.2.2.2.1

theorem variant_state_inputs (sync : Sync o f v current cursor) :
    Inputs v (current.values "s@1319" ++ [("i@1393",u64 cursor)]) := by
  intro nv member
  rcases List.mem_append.mp member with member | member
  · exact (sync.formals nv.1 (state_formal current nv member)).symm.trans
      (frozen_state_inputs sync nv (List.mem_append_left _ member))
  · exact sync.cursorRead nv member

theorem front_pair (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (white : spaceByte (byteAt o.af b.frozen.state.mem b.cursor) = false)
    (slash : b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor) ≠ 47) :
    ∃ t u, PairedPath o r.frozen r.variant t u ∧ Sync o t u b.current b.cursor ∧
      Inputs t (frontReads false (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)) b.cursor b.current.base) ∧
      Inputs u (frontReads true (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)) b.cursor b.current.base) ∧
      t.todo = .stmt Scan.bodyLeftTail :: .stmt Scan.bodyRightTail ::
        ScanSplit.marker o.finish b.cursor (ScanProgress.frozenTail o) ∧
      u.todo = .stmt ScanProgress.leftTail :: .stmt ScanProgress.rightTail ::
        ScanProgress.marker o.finish b.cursor (ScanProgress.variantTail o) := by
  let byte := b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)
  have inputsF : Inputs r.frozen (frontInput byte b.cursor b.current.base) := by
    intro nv member
    simp only [frontInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact r.frozenByte _ (by simp [byte])
    · exact frozen_state_inputs r.sync _ (by simp)
    · exact frozen_state_inputs r.sync _ (by simp [LexState.values])
  have inputsV : Inputs r.variant (frontInput byte b.cursor b.current.base) := by
    intro nv member
    simp only [frontInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact r.variantByte _ (by simp [byte])
    · exact variant_state_inputs r.sync _ (by simp)
    · exact variant_state_inputs r.sync _ (by simp [LexState.values])
  obtain ⟨outF,execF,readsF⟩ := front_certificate false byte b.cursor b.current.base white slash
  obtain ⟨outV,execV,readsV⟩ := front_certificate true byte b.cursor b.current.base white slash
  obtain ⟨t,u,path,sync,agreeF,agreeV,todoF,todoV,_,_⟩ := control_pair r.sync
    (by intro name member; exact List.mem_append_left _ member)
    (Simple.agrees_of_inputs inputsF) (Simple.agrees_of_inputs inputsV)
    r.frozenTodo r.variantTodo execF execV
  exact ⟨t,u,path,sync,inputs_of_agrees agreeF readsF,inputs_of_agrees agreeV readsV,todoF,todoV⟩

#print axioms front_pair

def vendorRest (variant : Bool) (o : ScanProgress.Origin) (b : BodyPoint o) : List Task :=
  .stmt (code variant "RLBRLR") :: .stmt (code variant "RLBRR") ::
    (if variant then ScanProgress.marker o.finish b.cursor (ScanProgress.variantTail o)
      else ScanSplit.marker o.finish b.cursor (ScanProgress.frozenTail o))

def carry (byte : BitVec 8) (cursor finish bad : Nat) : Symbolic.Env :=
  [("c@1484",.bits .w8 byte),("begin@1610",u64 cursor),
    ("end@1289",u64 finish),("bad_col@1360",u32 bad)]

structure EntryPoint (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) where
  frozen : Config
  variant : Config
  path : PairedPath o r.frozen r.variant frozen variant
  sync : Sync o frozen variant b.current b.cursor
  frozenReads : Inputs frozen (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
    b.cursor o.finish (b.cursor-b.current.base+1))
  variantReads : Inputs variant (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
    b.cursor o.finish (b.cursor-b.current.base+1))
  frozenTodo : frozen.todo = .stmt (vendor false) :: vendorRest false o b
  variantTodo : variant.todo = .stmt (vendor true) :: vendorRest true o b

theorem entry_of_front (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) (f v : Config)
    (front : PairedPath o r.frozen r.variant f v) (sync : Sync o f v b.current b.cursor)
    (inputsF : Inputs f (frontReads false (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)) b.cursor b.current.base))
    (inputsV : Inputs v (frontReads true (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)) b.cursor b.current.base))
    (todoF : f.todo = .stmt Scan.bodyLeftTail :: .stmt Scan.bodyRightTail ::
      ScanSplit.marker o.finish b.cursor (ScanProgress.frozenTail o))
    (todoV : v.todo = .stmt ScanProgress.leftTail :: .stmt ScanProgress.rightTail ::
      ScanProgress.marker o.finish b.cursor (ScanProgress.variantTail o)) :
    Nonempty (EntryPoint o b r) := by
  have argsF : Inputs f (Scan.Column.inputEnv b.cursor b.current.base) := by
    intro nv member
    simp only [Scan.Column.inputEnv,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl
    · exact inputsF _ (by simp [frontReads])
    · exact inputsF _ (by simp [frontReads])
  have argsV : Inputs v (ScanValues.Column.inputEnv b.cursor b.current.base) := by
    intro nv member
    simp only [ScanValues.Column.inputEnv,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl
    · exact inputsV _ (by simp [frontReads])
    · exact inputsV _ (by simp [frontReads,frontInput])
  obtain ⟨t,u,column,after,badF,badV,carryF,carryV,todoT,todoU⟩ :=
    column_pair sync argsF argsV todoF todoV
  have readsF : Inputs t (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
      b.cursor o.finish (b.cursor-b.current.base+1)) := by
    intro nv member
    simp only [carry,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact (carryF "c@1484" (by simp)).trans (inputsF ("c@1484",.bits .w8 (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))) (by simp [frontReads,frontInput]))
    · exact (carryF "begin@1610" (by simp)).trans (inputsF ("begin@1610",u64 b.cursor) (by simp [frontReads]))
    · exact after.endRead _ (by simp)
    · exact badF _ (by simp)
  have readsV : Inputs u (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
      b.cursor o.finish (b.cursor-b.current.base+1)) := by
    intro nv member
    simp only [carry,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact (carryV "c@1484" (by simp)).trans (inputsV ("c@1484",.bits .w8 (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))) (by simp [frontReads,frontInput]))
    · exact (carryV "begin@1610" (by simp)).trans (inputsV ("begin@1610",u64 b.cursor) (by simp [frontReads]))
    · exact after.header_inputs _ (by simp)
    · exact badV _ (by simp)
  let f1 := {t with todo := .stmt (code false "RLBRL") :: .stmt (code false "RLBRR") ::
    ScanSplit.marker o.finish b.cursor (ScanProgress.frozenTail o)}
  let v1 := {u with todo := .stmt (code true "RLBRL") :: .stmt (code true "RLBRR") ::
    ScanProgress.marker o.finish b.cursor (ScanProgress.variantTail o)}
  have first : PairedPath o t u f1 v1 := todo_pair o t u
    (by
      have next := step_seq lexerS3 {t with todo := ScanSplit.marker o.finish b.cursor (ScanProgress.frozenTail o)}
        (code false "RLBRL") (code false "RLBRR")
      change step lexerS3 {t with todo := .stmt Scan.bodyRightTail :: ScanSplit.marker o.finish b.cursor (ScanProgress.frozenTail o)} = _ at next
      rwa [Split.restore_todo todoT] at next)
    (by
      have next := step_seq shapeProgram {u with todo := ScanProgress.marker o.finish b.cursor (ScanProgress.variantTail o)}
        (code true "RLBRL") (code true "RLBRR")
      change step shapeProgram {u with todo := .stmt ScanProgress.rightTail :: ScanProgress.marker o.finish b.cursor (ScanProgress.variantTail o)} = _ at next
      rwa [Split.restore_todo todoU] at next)
  let f2 := {t with todo := .stmt (vendor false) :: vendorRest false o b}
  let v2 := {u with todo := .stmt (vendor true) :: vendorRest true o b}
  have second : PairedPath o f1 v1 f2 v2 := todo_pair o f1 v1
    (step_seq lexerS3 {t with todo := (.stmt (code false "RLBRR") :: ScanSplit.marker o.finish b.cursor (ScanProgress.frozenTail o))} (vendor false) (code false "RLBRLR"))
    (step_seq shapeProgram {u with todo := (.stmt (code true "RLBRR") :: ScanProgress.marker o.finish b.cursor (ScanProgress.variantTail o))} (vendor true) (code true "RLBRLR"))
  exact ⟨⟨f2,v2,front.trans (column.trans (first.trans second)),after.with_todo _ _,
    readsF,readsV,rfl,rfl⟩⟩

theorem nonslash_entry (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (white : spaceByte (byteAt o.af b.frozen.state.mem b.cursor) = false)
    (slash : b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor) ≠ 47) :
    Nonempty (EntryPoint o b r) := by
  obtain ⟨f,v,front,sync,inputsF,inputsV,todoF,todoV⟩ := front_pair o b r white slash
  exact entry_of_front o b r f v front sync inputsF inputsV todoF todoV

#print axioms nonslash_entry
end S4Shape.V2.ScanJoint.Identifier
