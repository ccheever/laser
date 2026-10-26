import S4Shape.V2.Prep.AllocationCuts
import Validator.Showcase.LexerCore.ScanSplit.Assembly

-- @ref LLP 0002.003#118-s4-the-route — retain call-site predicates on every prefix of a finite frozen scan path and compose them by determinism.
namespace S4Shape.Callee.ScanCoverage
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Scan ScanSplit
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

variable {start finish : Nat} {accept : Config → Prop}

 def Relevant (c : Config) : Prop :=
  ∃ dst name args site rest, c.todo = .stmt (.call dst name args site) :: rest ∧
    name ∈ ["vendor_end", "ident_end", "number_overflows", "template_end", "emit"]

 def Covers (accept : Config → Prop) (n : Nat) (c : Config) : Prop :=
  ∀ k, k < n → ∀ point, Steps lexerS3 k c point → point.frame = c.frame → point.callers = c.callers → accept point

 theorem Covers.trans (first : Steps lexerS3 n c d) (sameFrame : d.frame = c.frame)
    (sameCallers : d.callers = c.callers)
    (left : Covers accept n c) (right : Covers accept m d) :
    Covers accept (n+m) c := by
  intro k bound point prefix_ same callers
  by_cases earlier : k < n
  · exact left k earlier point prefix_ same callers
  · exact right (k-n) (by omega) point (cancel_prefix first prefix_ (by omega)) (same.trans sameFrame.symm) (callers.trans sameCallers.symm)

 theorem Covers.noAllocation
    (ordinary : ∀ point, ¬ Relevant point → accept point)
    (path : Steps lexerS3 n c t) (allocation : t.state.nextCell = c.state.nextCell) :
    Covers accept n c := by
  intro k earlier point prefix_ same callers
  apply ordinary point
  rintro ⟨dst,name,args,site,rest,pending,member⟩
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl
  all_goals exact no_call_inside_no_allocation path allocation prefix_ earlier pending (by rfl) (by decide)

 def Path (accept : Config → Prop) (a : EntryInput) (initial : LexState)
    (start finish : Nat) (c t : Config) : Prop :=
  ∃ n, Steps lexerS3 n c t ∧ AccessSafe lexerS3 a n c ∧
    ImmutablePreserved lexerS3 a c.state.mem t.state.mem ∧
    Effect LaserFragment.fn_934 c t (scanWrites a initial start finish) scanMutable ∧
    Covers accept n c

 noncomputable def Path.count (h : Path accept a initial start finish c t) : Nat := h.choose
 theorem Path.steps (h : Path accept a initial start finish c t) : Steps lexerS3 h.count c t := h.choose_spec.1
 theorem Path.safe (h : Path accept a initial start finish c t) : AccessSafe lexerS3 a h.count c := h.choose_spec.2.1
 theorem Path.immutable (h : Path accept a initial start finish c t) :
    ImmutablePreserved lexerS3 a c.state.mem t.state.mem := h.choose_spec.2.2.1
 theorem Path.effect (h : Path accept a initial start finish c t) :
    Effect LaserFragment.fn_934 c t (scanWrites a initial start finish) scanMutable := h.choose_spec.2.2.2.1
 theorem Path.covers (h : Path accept a initial start finish c t) : Covers accept h.count c := h.choose_spec.2.2.2.2
 theorem Path.forget (h : Path accept a initial start finish c t) : ScanSplit.Path a initial start finish c t :=
  ⟨h.count,h.steps,h.safe,h.immutable,h.effect⟩
 theorem Path.trans (left : Path accept a initial start finish c d)
    (right : Path accept a initial start finish d t) : Path accept a initial start finish c t :=
  ⟨left.count+right.count,left.steps.trans right.steps,
    access_safe_append left.steps left.safe right.safe,immutable_trans left.immutable right.immutable,
    left.effect.trans right.effect,left.covers.trans left.steps left.effect.1 left.effect.2.1 right.covers⟩
 theorem Path.of_noAllocation (ordinary : ∀ point, ¬ Relevant point → accept point)
    (h : ScanSplit.Path a initial start finish c t)
    (allocation : t.state.nextCell = c.state.nextCell) : Path accept a initial start finish c t :=
  ⟨h.count,h.steps,h.safe,h.immutable,h.effect,Covers.noAllocation ordinary h.steps allocation⟩
 theorem Path.of_read (ordinary : ∀ point, ¬ Relevant point → accept point)
    (live : LiveFrame LaserFragment.fn_934 c)
    (h : CoreRules.ReadPath lexerS3 a (LaserFragment.fn_934.params.flatMap paramNames) c t) :
    Path accept a initial start finish c t := by
  obtain ⟨n,steps,safe,immutable,same,callers,effect⟩ := h
  refine ⟨n,steps,safe,immutable,?_,Covers.noAllocation ordinary steps effect.1.1⟩
  exact ((effect_of_read live same callers effect).weaken (fun _ impossible => False.elim impossible)).allow_mutable (by simp)

 theorem Path.todoStep (ordinary : ∀ point, ¬ Relevant point → accept point)
    (a : EntryInput) (live : LiveFrame LaserFragment.fn_934 c)
    (next : step lexerS3 c = .next {c with todo := todo}) :
    Path accept a initial start finish c {c with todo := todo} :=
  Path.of_noAllocation ordinary (Split.Path.todoStep a live next) rfl

#print axioms Covers.trans
#print axioms Covers.noAllocation
#print axioms Path.trans
end S4Shape.Callee.ScanCoverage
