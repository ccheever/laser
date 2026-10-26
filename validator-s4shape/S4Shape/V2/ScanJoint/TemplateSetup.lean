import S4Shape.V2.ScanJoint.TemplateCode
import S4Shape.V2.ScanJoint.Quoted
import S4Shape.V2.ScanJoint.DecimalNoExponent

-- @ref LLP 0002.003#118-s4-the-route — execute the template caller's scalar setup without constructing a callee EntryPair.
namespace S4Shape.V2.ScanJoint.Quoted.Template
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (BodyPoint LoadedPoint Sync)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

structure CallPoint (q : Point o b r .template (arm false .template) (arm true .template)) where
  frozen : Config
  variant : Config
  path : PairedPath o q.frozen q.variant frozen variant
  sync : Sync o frozen variant b.current b.cursor
  frozenArguments : Inputs frozen [("$callArgument258",u64 b.cursor),("$callArgument259",u64 o.finish),("$callArgument260",u64 b.current.ntok)]
  frozenScratch : frozen.frame.read frozen.state "scratch_start@3421" = .ok (u64 b.current.ntok)
  variantScratch : variant.frame.read variant.state "scratch_start@3421" = .ok (u64 b.current.ntok)
  frozenTodo : frozen.todo = .stmt (call false) :: .stmt (copies false) :: .stmt (post false) :: Identifier.commitRest false o b
  variantTodo : variant.todo = .stmt (call true) :: .stmt (copies true) :: .stmt (post true) :: Identifier.commitRest true o b

theorem setup (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Point o b r .template (arm false .template) (arm true .template)) : Nonempty (CallPoint q) := by
  let tailF := .stmt (post false) :: Identifier.commitRest false o b
  let tailV := .stmt (post true) :: Identifier.commitRest true o b
  let innerF := Stmt.seq (.seq (argument false) (call false)) (copies false)
  let innerV := Stmt.seq (.seq (argument true) (call true)) (copies true)
  let f0 := {q.frozen with todo := .stmt (.seq (before false) innerF) :: tailF}
  let v0 := {q.variant with todo := .stmt (.seq (before true) innerV) :: tailV}
  have p0 : PairedPath o q.frozen q.variant f0 v0 := seq_pair o q.frozen q.variant
    (q.frozenTodo.trans (congrArg (fun s => Task.stmt s :: Identifier.commitRest false o b) (arm_shape false)))
    (q.variantTodo.trans (congrArg (fun s => Task.stmt s :: Identifier.commitRest true o b) (arm_shape true)))
  let f1 := {q.frozen with todo := .stmt (before false) :: .stmt innerF :: tailF}
  let v1 := {q.variant with todo := .stmt (before true) :: .stmt innerV :: tailV}
  have p1 : PairedPath o f0 v0 f1 v1 := seq_pair o f0 v0 rfl rfl
  have inputF : Inputs f1 (ScanSplit.Quoted.templateInput b.current.ntok b.cursor o.finish) := by
    intro nv member
    simp only [ScanSplit.Quoted.templateInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact Identifier.frozen_state_inputs q.sync _ (by simp [LexState.values])
    · exact Identifier.frozen_state_inputs q.sync _ (by simp)
    · exact q.sync.endRead _ (by simp)
  have inputV : Inputs v1 (ScanSplit.Quoted.templateInput b.current.ntok b.cursor o.finish) := by
    intro nv member
    simp only [ScanSplit.Quoted.templateInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact Identifier.variant_state_inputs q.sync _ (by simp [LexState.values])
    · exact q.sync.header_inputs _ (by simp)
    · exact q.sync.header_inputs _ (by simp)
  have protects (name : Name) (member : name ∈ Scan.scanKeep) : name ∈ keep := List.mem_append_left _ member
  obtain ⟨f,v,beforePath,beforeSync,agreeF,agreeV,todoF,todoV,_,_⟩ := scalar_pair
    (q.sync.with_todo f1.todo v1.todo) protects (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV)
    rfl rfl (before_certificate false _ _ _) (before_certificate true _ _ _)
  let f2 := {f with todo := .stmt (.seq (argument false) (call false)) :: .stmt (copies false) :: tailF}
  let v2 := {v with todo := .stmt (.seq (argument true) (call true)) :: .stmt (copies true) :: tailV}
  have p2 : PairedPath o f v f2 v2 := seq_pair o f v todoF todoV
  let f3 := {f with todo := .stmt (argument false) :: .stmt (call false) :: .stmt (copies false) :: tailF}
  let v3 := {v with todo := .stmt (argument true) :: .stmt (call true) :: .stmt (copies true) :: tailV}
  have p3 : PairedPath o f2 v2 f3 v3 := seq_pair o f2 v2 rfl rfl
  obtain ⟨t,u,argPath,argSync,afterF,afterV,todoT,todoU,_,_⟩ := scalar_pair
    (beforeSync.with_todo f3.todo v3.todo) protects agreeF agreeV rfl rfl
    (argument_certificate false _ _ _) (argument_certificate true _ _ _)
  refine ⟨⟨t,u,p0.trans (p1.trans (beforePath.trans (p2.trans (p3.trans argPath)))),argSync,?_,
    afterF _ _ (scratch_read false _ _ _),afterV _ _ (scratch_read true _ _ _),todoT,todoU⟩⟩
  intro nv member
  simp only [List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl | rfl <;> exact afterF _ _ rfl

def CallTailReplay : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Point o b r .template (arm false .template) (arm true .template)) (tp : CallPoint q),
    Decimal.TailResult o b tp.frozen tp.variant

theorem template_of_call_tail (row : CallTailReplay) : ArmReplay .template := by
  intro o b r q
  obtain ⟨tp⟩ := setup o b r q
  rcases row o b r q tp with ⟨f,v,path,finish⟩ | ⟨h,path,larger⟩
  · exact Or.inl ⟨f,v,tp.path.trans path,finish⟩
  · exact Or.inr ⟨h,tp.path.trans path,larger⟩

#print axioms setup
#print axioms template_of_call_tail
end S4Shape.V2.ScanJoint.Quoted.Template
