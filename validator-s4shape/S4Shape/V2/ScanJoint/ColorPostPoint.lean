import S4Shape.V2.ScanJoint.ColorPrefix
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostCode

-- @ref LLP 0002.003#118-s4-the-route — retain the shared loop endpoint, checked count subtraction and actual lookahead continuation.
namespace S4Shape.V2.ScanJoint.Quoted.Color
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (BodyPoint LoadedPoint)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def coordinates (begin next finish base : Nat) : List (Name × Value) :=
  [("i@1393",u64 next),("begin@1610",u64 begin),("end@1289",u64 finish),("bad_col@1360",u32 (begin-base+1))]

structure PostPoint (q : Point o b r .color (arm false .color) (arm true .color)) where
  frozen : Config
  variant : Config
  next : Nat
  path : PairedPath o q.frozen q.variant frozen variant
  facts : Facts o frozen variant next o.finish
  invariant : ScanInvariant o.af frozen o.initial b.current o.start o.finish next o.available
  frozenEffect : Effect LaserFragment.fn_934 q.frozen frozen (fun _ => False)
  variantEffect : Effect shapeScan q.variant variant (fun _ => False)
  frozenKnown : Inputs frozen (coordinates b.cursor next o.finish o.initial.base)
  variantKnown : Inputs variant (coordinates b.cursor next o.finish o.initial.base)
  frozenInput : Inputs frozen (ScanSplit.Quoted.colorPostInput b.cursor next o.finish)
  variantInput : Inputs variant (ScanSplit.Quoted.colorCaptureInput b.cursor next o.finish)
  lower : b.cursor < next
  upper : next ≤ o.finish
  frozenTodo : frozen.todo = .stmt ScanSplit.Quoted.colorPost :: Identifier.commitRest false o b
  variantTodo : variant.todo = .stmt post :: Identifier.commitRest true o b

theorem post_point (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Point o b r .color (arm false .color) (arm true .color)) : Nonempty (PostPoint q) := by
  obtain ⟨p⟩ := color_prefix o b r q
  have heldF := held_after q.frozenReads p.path.frozen.frame p.frozenRead
  have heldV := held_after q.variantReads p.path.variant.frame p.variantRead
  have inputF : Inputs p.frozen (ScanSplit.Quoted.colorCaptureInput b.cursor p.next o.finish) := by
    intro nv member
    simp only [ScanSplit.Quoted.colorCaptureInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact p.facts.frozen.inputs _ (by simp [ScanSplit.Quoted.colorEnv])
    · exact heldF _ (by simp [Identifier.carry])
    · exact p.facts.frozen.inputs _ (by simp [ScanSplit.Quoted.colorEnv])
  have inputV : Inputs p.variant (ScanSplit.Quoted.colorCaptureInput b.cursor p.next o.finish) := by
    intro nv member
    simp only [ScanSplit.Quoted.colorCaptureInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact p.facts.variant.inputs _ (by simp [ScanProgress.Decimal.env])
    · exact heldV _ (by simp [Identifier.carry])
    · exact p.facts.variant.inputs _ (by simp [ScanProgress.Decimal.env])
  have runF := ScanSplit.Quoted.color_capture_run (a := o.af) (begin := b.cursor) (next := p.next) (finish := o.finish)
    (fetch := Symbolic.byteFetch "b" o.af.source (o.af.n+64) p.frozen.state.mem)
  have runV := capture_certificate o.av p.variant.state.mem b.cursor p.next o.finish
  obtain ⟨cf,cv,capPath,capFacts,frameCF,frameCV,readCF,readCV,agreeCF,agreeCV,todoCF,todoCV⟩ :=
    read_exec_pair_env p.facts inputF inputV p.frozenTodo p.variantTodo runF runV
      (show Symbolic.read (ScanSplit.Quoted.colorCaptureEnv b.cursor p.next o.finish) "i@1393" = .ok (u64 p.next) from rfl)
      (show Hoare.Symbolic.read (ScanSplit.Quoted.colorCaptureInput b.cursor p.next o.finish) "i@1393" = .ok (u64 p.next) from rfl)
  have guardInputF : Inputs cf (ScanSplit.Quoted.colorCaptureEnv b.cursor p.next o.finish) := by
    intro nv member
    simp only [ScanSplit.Quoted.colorCaptureEnv,ScanSplit.Quoted.colorCaptureInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl <;> exact agreeCF _ _ rfl
  have guardInputV : Inputs cv (ScanSplit.Quoted.colorCaptureInput b.cursor p.next o.finish) := by
    intro nv member
    simp only [ScanSplit.Quoted.colorCaptureInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl <;> exact agreeCV _ _ rfl
  have small : p.next ≤ 9007199254740991 := by
    have := p.upper; have := q.sync.finish_bound; have : o.af.n ≤ 16777214 := q.sync.frozenInv.1.1.1.1; omega
  have ordered : b.cursor ≤ p.next := by have := p.lower; omega
  have runGF := ScanSplit.Quoted.color_guard_run (a := o.af) (begin := b.cursor) (next := p.next) (finish := o.finish)
    (fetch := Symbolic.byteFetch "b" o.af.source (o.af.n+64) cf.state.mem) ordered small
  have runGV := guard_certificate o.av cv.state.mem b.cursor p.next o.finish ordered small
  obtain ⟨f,v,guardPath,lastFacts,frameF,frameV,readF,readV,agreeF,agreeV,todoF,todoV⟩ :=
    read_exec_pair_env capFacts guardInputF guardInputV todoCF todoCV runGF runGV
      (show Symbolic.read (ScanSplit.Quoted.colorGuardEnv b.cursor p.next o.finish) "i@1393" = .ok (u64 p.next) from rfl)
      (show Hoare.Symbolic.read (ScanSplit.Quoted.colorCaptureInput b.cursor p.next o.finish) "i@1393" = .ok (u64 p.next) from rfl)
  have captured := p.path.trans capPath
  have fullPath := captured.trans guardPath
  have readCF' : ReadEffect keep q.frozen.frame p.frozen.state cf.state := by simpa only [p.path.frozen.frame] using readCF
  have readCV' : ReadEffect keep q.variant.frame p.variant.state cv.state := by simpa only [p.path.variant.frame] using readCV
  have readF' : ReadEffect keep q.frozen.frame cf.state f.state := by simpa only [captured.frozen.frame] using readF
  have readV' : ReadEffect keep q.variant.frame cv.state v.state := by simpa only [captured.variant.frame] using readV
  have fullReadF := p.frozenRead.trans (readCF'.trans readF')
  have fullReadV := p.variantRead.trans (readCV'.trans readV')
  have names (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ keep :=
    List.mem_append_left _ (Scan.scan_readonly ▸ member)
  have effectF := effect_of_read q.sync.frozenLive fullPath.frozen.frame fullPath.frozen.callers
    (ScanSplit.Quoted.read_restrict fullReadF names)
  have effectV := effect_of_read q.sync.variantLive fullPath.variant.frame fullPath.variant.callers
    (ScanSplit.Quoted.read_restrict fullReadV (by intro name member; apply names name; rwa [ScanProgress.params_eq] at member))
  have lower : b.cursor < p.next := by have := p.lower; omega
  have inv := ScanSplit.Quoted.invariant_of_read_cursor q.sync.frozenInv fullPath.frozen.frame fullReadF
    (fun _ member => List.mem_append_left _ member) (Nat.le_of_lt lower) p.upper
    (lastFacts.frozen.inputs ("i@1393",u64 p.next) (by simp [ScanSplit.Quoted.colorEnv]))
  have heldF := held_after q.frozenReads fullPath.frozen.frame fullReadF
  have heldV := held_after q.variantReads fullPath.variant.frame fullReadV
  have base := ScanDecimal.invariant_bounds q.sync.frozenInv
  refine ⟨⟨f,v,p.next,fullPath,lastFacts,inv,effectF,effectV,?_,?_,?_,?_,lower,p.upper,todoF,todoV⟩⟩
  · intro nv member
    simp only [coordinates,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact lastFacts.frozen.inputs _ (by simp [ScanSplit.Quoted.colorEnv])
    · exact heldF ("begin@1610",u64 b.cursor) (by simp [Identifier.carry])
    · exact heldF ("end@1289",u64 o.finish) (by simp [Identifier.carry])
    · simpa only [base.2.2.2.2] using heldF ("bad_col@1360",u32 (b.cursor-b.current.base+1)) (by simp [Identifier.carry])
  · intro nv member
    simp only [coordinates,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact lastFacts.variant.inputs _ (by simp [ScanProgress.Decimal.env])
    · exact heldV ("begin@1610",u64 b.cursor) (by simp [Identifier.carry])
    · exact heldV ("end@1289",u64 o.finish) (by simp [Identifier.carry])
    · simpa only [base.2.2.2.2] using heldV ("bad_col@1360",u32 (b.cursor-b.current.base+1)) (by simp [Identifier.carry])
  · intro nv member
    simp only [ScanSplit.Quoted.colorPostInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl <;> exact agreeF _ _ rfl
  · intro nv member
    simp only [ScanSplit.Quoted.colorCaptureInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl <;> exact agreeV _ _ rfl

#print axioms post_point
end S4Shape.V2.ScanJoint.Quoted.Color
