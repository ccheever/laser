import STune.Split.Values.Guards
import STune.Split.Values.Assignments

/-!
[inferred] A block restart shares demanded values, while its Boolean claims
relate source values to the target NZCV flags. Dead inputs remain distinct.
-- @ref LLP 0002.003#34-producers — interpret block entry claims on two actual machines.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] common Certificate.source

def cset (condition : BitVec 4) (flags : Addr) : Addr :=
  Operation.eval (.select .x64 .csinc condition) 0 0 0 flags

theorem cset_value (condition : BitVec 4) (flags : Addr) :
    cset condition flags = booleanValue (flagTest flags condition) false := by
  simp [cset,Operation.eval,Arm64.Width.bits,booleanValue,flagTest]

def Shared (block : Certificate.Block) (q : Nat) : Prop := q = 33 ∨ q = 30 ∨ q ∈ common block.start

instance (block : Certificate.Block) (q : Nat) : Decidable (Shared block q) := by
  unfold Shared
  infer_instance

def flagsTerm (block : Certificate.Block) : Term :=
  if block.flagsEqual || decide (Shared block 32) then .input ⟨0,0,32⟩ else .input ⟨1,0,32⟩

def entryTerm (block : Certificate.Block) (q : Nat) : Term :=
  match block.claims.find? (fun claim => claim.1 == q) with
  | none => .input ⟨0,0,q⟩
  | some claim => Symbolic.norm (.select .x64 .csinc (BitVec.ofNat 4 claim.2)) zero zero zero (flagsTerm block)

theorem initial_source (block : Certificate.Block) (q : Nat) :
    (initial block).source q = if q = 32 ∧ block.flagsEqual then flagsTerm block else entryTerm block q := rfl

theorem initial_target (block : Certificate.Block) (q : Nat) :
    (initial block).target q = if q = 32 then flagsTerm block else
      if Shared block q then entryTerm block q else .input ⟨1,0,q⟩ := rfl

def adrAt (base : Addr) (index : Nat) : Addr :=
  match Certificate.source index with
  | .adr false _ offset => base+BitVec.ofNat 64 (4*index)+offset
  | _ => 0

def ADRBased (environment : Environment) (base : Addr) : Prop :=
  ∀ index, environment ⟨4,index,0⟩ = adrAt base index

def entryEnvironment (base : Addr) (source target : Arm64.State) : Environment := fun symbol =>
  if symbol.kind = 0 then SClean.Expressions.view source symbol.location
  else if symbol.kind = 1 then SClean.Expressions.view target symbol.location
  else if symbol.kind = 3 then base else if symbol.kind = 4 then adrAt base symbol.index else 0

structure EntryInvariant (block : Certificate.Block) (source target : Arm64.State) : Prop where
  common : ∀ q ∈ common block.start, SClean.Expressions.view source q = SClean.Expressions.view target q
  stack : source.sp = target.sp
  flags : block.flagsEqual = true → SClean.Expressions.view source 32 = SClean.Expressions.view target 32
  claims : ∀ claim ∈ block.claims, SClean.Expressions.view source claim.1 =
    cset (BitVec.ofNat 4 claim.2) (SClean.Expressions.view target 32)

theorem shared_equal (block : Certificate.Block) (source target : Arm64.State)
    (entry : EntryInvariant block source target) (q : Nat) (ordinary : q ≠ 30) (shared : Shared block q) :
    SClean.Expressions.view source q = SClean.Expressions.view target q := by
  rcases shared with rfl | rfl | member
  · simpa [SClean.Expressions.view] using entry.stack
  · contradiction
  · exact entry.common q member

theorem flagsTerm_eval (block : Certificate.Block) (base : Addr) (source target : Arm64.State)
    (entry : EntryInvariant block source target) :
    (flagsTerm block).eval (entryEnvironment base source target) = SClean.Expressions.view target 32 := by
  unfold flagsTerm
  split
  · rename_i accepted
    simp only [Bool.or_eq_true] at accepted
    change SClean.Expressions.view source 32 = SClean.Expressions.view target 32
    rcases accepted with flags | shared
    · exact entry.flags flags
    · exact shared_equal block source target entry 32 (by decide) (of_decide_eq_true shared)
  · rfl

theorem entryTerm_eval (block : Certificate.Block) (base : Addr) (source target : Arm64.State)
    (entry : EntryInvariant block source target) (q : Nat) :
    (entryTerm block q).eval (entryEnvironment base source target) = SClean.Expressions.view source q := by
  unfold entryTerm
  cases found : block.claims.find? (fun claim => claim.1 == q) with
  | none => rfl
  | some claim =>
    have member := List.mem_of_find?_eq_some found
    have same : claim.1 = q := by simpa only [beq_iff_eq] using List.find?_some found
    have actual := entry.claims claim member
    rw [same] at actual
    simp only [Symbolic.norm,Term.normalize_eval,apply_eval,zero,Term.eval,flagsTerm_eval block base source target entry]
    exact actual.symm

theorem initial_holds (block : Certificate.Block) (base : Addr) (source target : Arm64.State)
    (entry : EntryInvariant block source target) :
    Holds (initial block).source (entryEnvironment base source target) source ∧
      Holds (initial block).target (entryEnvironment base source target) target := by
  constructor
  · intro q ordinary valid
    rw [interpretation_view _ q ordinary,initial_source]
    split
    · rename_i flags
      rw [flagsTerm_eval block base source target entry]
      rcases flags with ⟨rfl,equal⟩
      exact (entry.flags equal).symm
    · exact entryTerm_eval block base source target entry q
  · intro q ordinary valid
    rw [interpretation_view _ q ordinary,initial_target]
    split
    · rename_i equal
      subst q
      exact flagsTerm_eval block base source target entry
    · split
      · rename_i shared
        exact (entryTerm_eval block base source target entry q).trans
          (shared_equal block source target entry q ordinary.2 shared)
      · rfl

theorem entry_based (block : Certificate.Block) (base : Addr) (source target : Arm64.State) :
    Based (entryEnvironment base source target) base ∧ ADRBased (entryEnvironment base source target) base :=
  ⟨rfl,fun _ => rfl⟩

theorem adr_based_extend (environment : Environment) (base : Addr) (index : Nat) (new : Environment)
    (based : ADRBased environment base) : ADRBased (SClean.Interpretation.extend environment index new) base := by
  intro site
  change (Term.input ⟨4,site,0⟩).eval (SClean.Interpretation.extend environment index new) = adrAt base site
  rw [SClean.Interpretation.old_eval environment index new _
    (SClean.Interpretation.input_stable index ⟨4,site,0⟩ (Or.inl (by simp [SClean.Interpretation.fixed])))]
  exact based site

#print axioms initial_holds
end STune.Split.Values
