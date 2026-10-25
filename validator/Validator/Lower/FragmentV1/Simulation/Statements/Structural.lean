import Validator.Lower.FragmentV1.Simulation.Statements.NodeKeys

/-!
[inferred] Structural paths in a statement tree are unique. Children are
separated by their first path tag; administrative loop/branch nodes use the
same reserved tags as ControlContext and the certificate builder.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — structural paths distinguish node labels even when source syntax repeats.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

def Under (parent child : List Nat) : Prop := ∃ suffix, child = parent++suffix

theorem under_refl (path : List Nat) : Under path path := ⟨[], by simp⟩

theorem under_step {path child : List Nat} {tag : Nat} (h : Under (path++[tag]) child) : Under path child := by
  obtain ⟨suffix, rfl⟩ := h
  exact ⟨tag::suffix, by simp [List.append_assoc]⟩

theorem under_child_ne {path child : List Nat} {tag : Nat} (h : Under (path++[tag]) child) : child ≠ path := by
  obtain ⟨suffix, rfl⟩ := h
  intro he
  have length := congrArg List.length he
  simp only [List.length_append, List.length_singleton] at length
  omega

theorem under_tags_ne {path first second : List Nat} {a b : Nat}
    (ha : Under (path++[a]) first) (hb : Under (path++[b]) second) (hne : a ≠ b) : first ≠ second := by
  obtain ⟨left, rfl⟩ := ha
  obtain ⟨right, rfl⟩ := hb
  intro he
  have tails : a::left = b::right := by
    apply List.append_cancel_left (as := path)
    simpa only [List.append_assoc, List.singleton_append] using he
  exact hne (List.cons.inj tails).1

theorem tagged_paths_nodup (path : List Nat) (groups : List (Nat × List (List Nat)))
    (tags : (groups.map (·.1)).Nodup)
    (children : ∀ group ∈ groups, group.2.Nodup)
    (inside : ∀ group ∈ groups, ∀ child ∈ group.2, Under (path++[group.1]) child) :
    (groups.flatMap (·.2)).Nodup := by
  induction groups with
  | nil => exact List.nodup_nil
  | cons group groups ih =>
    have tagFacts := List.nodup_cons.mp tags
    rw [List.flatMap_cons, List.nodup_append]
    refine ⟨children group (by simp), ih tagFacts.2
      (fun g hg => children g (by simp [hg]))
      (fun g hg => inside g (by simp [hg])), ?_⟩
    intro first hf second hs
    obtain ⟨other, ho, hs⟩ := List.mem_flatMap.mp hs
    have ne : group.1 ≠ other.1 := by
      intro same
      exact tagFacts.1 (List.mem_map.mpr ⟨other, ho, same.symm⟩)
    exact under_tags_ne (inside group (by simp) first hf) (inside other (by simp [ho]) second hs) ne

theorem tree_paths_properties (path : List Nat) (groups : List (Nat × List (List Nat)))
    (tags : (groups.map (·.1)).Nodup)
    (children : ∀ group ∈ groups, group.2.Nodup)
    (inside : ∀ group ∈ groups, ∀ child ∈ group.2, Under (path++[group.1]) child) :
    (path :: groups.flatMap (·.2)).Nodup ∧
      ∀ child ∈ path :: groups.flatMap (·.2), Under path child := by
  refine ⟨List.nodup_cons.mpr ⟨?_, tagged_paths_nodup path groups tags children inside⟩, ?_⟩
  · intro member
    obtain ⟨group, hg, hm⟩ := List.mem_flatMap.mp member
    exact under_child_ne (inside group hg path hm) rfl
  · intro child hm
    rcases List.mem_cons.mp hm with rfl | hm
    · exact under_refl _
    · obtain ⟨group, hg, hc⟩ := List.mem_flatMap.mp hm
      exact under_step (inside group hg child hc)

def statementPaths (path : List Nat) (stmt : Stmt) : List (List Nat) :=
  path :: match stmt with
  | .seq first second => statementPaths (path++[0]) first ++ statementPaths (path++[1]) second
  | .ite prep _ yes no =>
    statementPaths (path++[0]) prep ++ [path++[1]] ++
    statementPaths (path++[2]) yes ++ statementPaths (path++[3]) no
  | .while prep _ _ body =>
    [path++[0]] ++ statementPaths (path++[1]) prep ++ [path++[2]] ++
    statementPaths (path++[3]) body ++ [path++[4], path++[5]]
  | _ => []
termination_by structural stmt

theorem statementPaths_properties (path : List Nat) (stmt : Stmt) :
    (statementPaths path stmt).Nodup ∧ ∀ child ∈ statementPaths path stmt, Under path child := by
  induction stmt generalizing path with
  | seq first second ihFirst ihSecond =>
    let groups := [(0, statementPaths (path++[0]) first), (1, statementPaths (path++[1]) second)]
    have children : ∀ group ∈ groups, group.2.Nodup := by
      intro group hm
      simp only [groups, List.mem_cons, List.not_mem_nil, or_false] at hm
      rcases hm with rfl | rfl
      · exact (ihFirst _).1
      · exact (ihSecond _).1
    have inside : ∀ group ∈ groups, ∀ child ∈ group.2, Under (path++[group.1]) child := by
      intro group hm child hc
      simp only [groups, List.mem_cons, List.not_mem_nil, or_false] at hm
      rcases hm with rfl | rfl
      · exact (ihFirst _).2 child hc
      · exact (ihSecond _).2 child hc
    have result := tree_paths_properties path groups (by simp [groups]) children inside
    rw [statementPaths]
    simpa only [groups, List.flatMap_cons, List.flatMap_nil, List.append_nil] using result
  | ite prep condition yes no ihPrep ihYes ihNo =>
    let groups := [(0, statementPaths (path++[0]) prep), (1, [path++[1]]),
      (2, statementPaths (path++[2]) yes), (3, statementPaths (path++[3]) no)]
    have children : ∀ group ∈ groups, group.2.Nodup := by
      intro group hm
      simp only [groups, List.mem_cons, List.not_mem_nil, or_false] at hm
      rcases hm with rfl | rfl | rfl | rfl
      · exact (ihPrep _).1
      · simp
      · exact (ihYes _).1
      · exact (ihNo _).1
    have inside : ∀ group ∈ groups, ∀ child ∈ group.2, Under (path++[group.1]) child := by
      intro group hm child hc
      simp only [groups, List.mem_cons, List.not_mem_nil, or_false] at hm
      rcases hm with rfl | rfl | rfl | rfl
      · exact (ihPrep _).2 child hc
      · have same : child = path++[1] := List.mem_singleton.mp hc
        subst child; exact under_refl _
      · exact (ihYes _).2 child hc
      · exact (ihNo _).2 child hc
    have result := tree_paths_properties path groups (by simp [groups]) children inside
    rw [statementPaths]
    simpa only [groups, List.flatMap_cons, List.flatMap_nil, List.append_nil,
      List.cons_append, List.nil_append, List.append_assoc] using result
  | «while» prep condition ann body ihPrep ihBody =>
    let groups := [(0, [path++[0]]), (1, statementPaths (path++[1]) prep), (2, [path++[2]]),
      (3, statementPaths (path++[3]) body), (4, [path++[4]]), (5, [path++[5]])]
    have children : ∀ group ∈ groups, group.2.Nodup := by
      intro group hm
      simp only [groups, List.mem_cons, List.not_mem_nil, or_false] at hm
      rcases hm with rfl | rfl | rfl | rfl | rfl | rfl
      · simp
      · exact (ihPrep _).1
      · simp
      · exact (ihBody _).1
      · simp
      · simp
    have inside : ∀ group ∈ groups, ∀ child ∈ group.2, Under (path++[group.1]) child := by
      intro group hm child hc
      simp only [groups, List.mem_cons, List.not_mem_nil, or_false] at hm
      rcases hm with rfl | rfl | rfl | rfl | rfl | rfl
      · have same : child = path++[0] := List.mem_singleton.mp hc
        subst child; exact under_refl _
      · exact (ihPrep _).2 child hc
      · have same : child = path++[2] := List.mem_singleton.mp hc
        subst child; exact under_refl _
      · exact (ihBody _).2 child hc
      · have same : child = path++[4] := List.mem_singleton.mp hc
        subst child; exact under_refl _
      · have same : child = path++[5] := List.mem_singleton.mp hc
        subst child; exact under_refl _
    have result := tree_paths_properties path groups (by simp [groups]) children inside
    rw [statementPaths]
    simpa only [groups, List.flatMap_cons, List.flatMap_nil, List.append_nil,
      List.cons_append, List.nil_append, List.append_assoc] using result
  | skip | assign destination value | guard condition site code | fact fact
  | invariant clause | checkAccess buffer index fields write check
  | loadLane destination buffer offset check | storeLane buffer offset value check
  | load destination buffer index field check | store buffer index field value check
  | call destinations function args site | ret values | breakLoop | continueLoop =>
    all_goals exact ⟨by simp [statementPaths], by simp [statementPaths, under_refl]⟩

theorem statementKeys_paths (fn : Name) (path : List Nat) (stmt : Stmt) :
    (statementKeys fn path stmt).map (·.2.1) = statementPaths path stmt := by
  induction stmt generalizing path
  all_goals rw [statementKeys, statementPaths]
  all_goals try simp_all only [List.map_cons, List.map_append, List.map_nil]
  all_goals first | rfl | (intros; contradiction)

theorem statementKeys_nodup (fn : Name) (path : List Nat) (stmt : Stmt) :
    (statementKeys fn path stmt).Nodup := by
  apply List.Pairwise.of_map (S := fun a b : List Nat => a ≠ b) (fun key : NodeKey => key.2.1) (fun a b hn he => hn (congrArg (fun key : NodeKey => key.2.1) he))
  rw [statementKeys_paths]
  exact (statementPaths_properties path stmt).1

#print axioms statementKeys_nodup
end Validator.Lower.FragmentV1.Simulation.Statements
