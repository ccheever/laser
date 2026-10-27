import SInline.ReadSupport
import Validator.Showcase.FragmentV1Rules.Locals

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — scalar argument reads cannot overlap a reserved buffer region.
namespace SInline.ReadRoots
open Validator Showcase.FragmentV1 Hoare Hoare.Symbolic

 theorem binding_exists (f : Frame) (name : Name)
    (member : name ∈ f.bindings.map (fun b => b.decl.name)) : ∃ binding, f.binding name = .ok binding := by
  rcases f with ⟨fn,bindings,buffers,results⟩
  induction bindings with
  | nil => simp at member
  | cons first rest ih =>
    by_cases same : first.decl.name == name
    · exact ⟨first,by simp only [Frame.binding,List.find?_cons,same,↓reduceIte,Option.toExcept]⟩
    · have later : name ∈ rest.map (fun b => b.decl.name) := by
        simp only [List.map_cons,List.mem_cons] at member
        exact member.resolve_left (by intro equal; exact same (by simp [equal]))
      simpa only [Frame.binding,List.find?_cons,same,↓reduceIte] using ih later

mutual
 def scalarOnly : Expr → Bool
  | .len _ => false
  | .local _ | .lit _ => true
  | .unary _ _ e | .boolNot e | .cast _ _ e | .inRange _ e .. => scalarOnly e
  | .binary _ _ a b | .andThen a b | .orElse a b | .safe _ _ a b .. => scalarOnly a && scalarOnly b
  | .lane _ es => scalarList es
 def scalarList : List Expr → Bool
  | [] => true
  | e::es => scalarOnly e && scalarList es
end

def ScalarRoots (roots : List Root) : Prop := ∀ root ∈ roots, ∃ cell, root = .scalar cell

 theorem scalar_append (xs : ScalarRoots left) (ys : ScalarRoots right) : ScalarRoots (left++right) := by
  intro root member
  rcases List.mem_append.mp member with member | member
  · exact xs root member
  · exact ys root member

mutual
 theorem read (f : Frame) (e : Expr) (scalarSyntax : scalarOnly e = true)
    (declared : ∀ n ∈ ReadSupport.used e, ∃ binding, f.binding n = .ok binding) :
    ∃ roots, Showcase.FragmentV1.reads f e = .ok roots ∧ ScalarRoots roots := by
  cases e with
  | lit value => exact ⟨[],rfl,by simp [ScalarRoots]⟩
  | len name => cases scalarSyntax
  | «local» name =>
    obtain ⟨binding,found⟩ := declared name (by simp [ReadSupport.used])
    exact ⟨[.scalar binding.root],by simp only [Showcase.FragmentV1.reads,found,Bind.bind,Except.bind]; rfl,
      by intro root member; rcases List.mem_singleton.mp member with rfl; exact ⟨binding.root,rfl⟩⟩
  | unary op sign e | boolNot e | cast width sign e | inRange sign e lo hi =>
    all_goals exact read f e scalarSyntax declared
  | binary op sign left right | andThen left right | orElse left right | safe op sign left right lo hi =>
    all_goals
      obtain ⟨first,firstRun,firstRoots⟩ := read f left (Bool.and_eq_true_iff.mp scalarSyntax).1
        (fun n member => declared n (List.mem_append_left _ member))
      obtain ⟨last,lastRun,lastRoots⟩ := read f right (Bool.and_eq_true_iff.mp scalarSyntax).2
        (fun n member => declared n (List.mem_append_right _ member))
      exact ⟨first++last,by simp only [Showcase.FragmentV1.reads,firstRun,lastRun,Bind.bind,Except.bind]; rfl,
        scalar_append firstRoots lastRoots⟩
  | lane op es => exact readList f es scalarSyntax declared
 theorem readList (f : Frame) (es : List Expr) (scalarSyntax : scalarList es = true)
    (declared : ∀ n ∈ ReadSupport.usedList es, ∃ binding, f.binding n = .ok binding) :
    ∃ roots, Showcase.FragmentV1.readList f es = .ok roots ∧ ScalarRoots roots := by
  cases es with
  | nil => exact ⟨[],rfl,by simp [ScalarRoots]⟩
  | cons e es =>
    obtain ⟨first,firstRun,firstRoots⟩ := read f e (Bool.and_eq_true_iff.mp scalarSyntax).1
      (fun n member => declared n (List.mem_append_left _ member))
    obtain ⟨last,lastRun,lastRoots⟩ := readList f es (Bool.and_eq_true_iff.mp scalarSyntax).2
      (fun n member => declared n (List.mem_append_right _ member))
    exact ⟨first++last,by simp only [Showcase.FragmentV1.readList,firstRun,lastRun,Bind.bind,Except.bind]; rfl,
      scalar_append firstRoots lastRoots⟩
end

 theorem reserved_buffer (roots : List Root) (scalar : ScalarRoots roots) (name : Name) :
    overlap roots [.region name] = false := by
  apply List.any_eq_false.mpr
  intro root member
  obtain ⟨cell,rfl⟩ := scalar root member
  change ¬ false = true
  decide

 theorem safe (f : Frame) (e : Expr) (scalarSyntax : scalarOnly e = true)
    (declared : ∀ n ∈ ReadSupport.used e, ∃ binding, f.binding n = .ok binding) (name : Name) :
    ∃ roots, Showcase.FragmentV1.reads f e = .ok roots ∧ overlap roots [.region name] = false := by
  obtain ⟨roots,run,scalar⟩ := read f e scalarSyntax declared
  exact ⟨roots,run,reserved_buffer roots scalar name⟩

#print axioms safe
end SInline.ReadRoots
