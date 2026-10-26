import S4Shape.Callee.Sync

/-!
[observed] Root identities affect borrow reservation, but scalar reads use cells.
The existing parent entry relation permits independent relabeling of private
roots. This transport preserves that relation; it does not identify a relabeled
configuration with the actual result of prepareCall.
-- @ref LLP 0002.003#118-s4-the-route — isolate the private-root normalization needed at nested prepared calls.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

def relabelBindingRoots (ρ : Nat → Nat) (b : Binding) : Binding :=
  {b with root := ρ b.root}

def relabelFrameRoots (ρ : Nat → Nat) (f : Frame) : Frame :=
  {f with bindings := f.bindings.map (relabelBindingRoots ρ)}

def relabelRoots (ρ : Nat → Nat) (c : Config) : Config :=
  {c with frame := relabelFrameRoots ρ c.frame}

theorem relabelRoots_binding (ρ : Nat → Nat) (f : Frame) (name : Name) :
    (relabelFrameRoots ρ f).binding name = (f.binding name).map (relabelBindingRoots ρ) := by
  simp only [Frame.binding,relabelFrameRoots,List.find?_map,Function.comp_def,
    relabelBindingRoots]
  cases f.bindings.find? (·.decl.name == name) <;> rfl

theorem relabelRoots_read (ρ : Nat → Nat) (f : Frame) (s : State) (name : Name) :
    (relabelFrameRoots ρ f).read s name = f.read s name := by
  simp only [Frame.read,relabelRoots_binding]
  cases f.binding name <;> rfl

theorem relabelRoots_ready (ρ : Nat → Nat) (ready : FrameReady fn c)
    (injective : Function.Injective ρ)
    (bounded : ∀ root, root < c.state.nextCell → ρ root < c.state.nextCell) :
    FrameReady fn (relabelRoots ρ c) := by
  obtain ⟨function,results,decls,distinct,bounds,roots,formals,private_,fresh,ranks⟩ := ready
  refine ⟨function,results,?_,?_,?_,?_,?_,?_,fresh,ranks⟩
  · simpa only [relabelRoots,relabelFrameRoots,List.map_map,Function.comp_def,
      relabelBindingRoots] using decls
  · simpa only [relabelRoots,relabelFrameRoots,List.map_map,Function.comp_def,
      relabelBindingRoots] using distinct
  · intro b member
    obtain ⟨original,originalMember,rfl⟩ := List.mem_map.mp member
    exact ⟨(bounds original originalMember).1,bounded _ (bounds original originalMember).2.1,
      (bounds original originalMember).2.2⟩
  · intro b member d other
    obtain ⟨b,memberB,rfl⟩ := List.mem_map.mp member
    obtain ⟨d,memberD,rfl⟩ := List.mem_map.mp other
    exact (Function.Injective.eq_iff injective).trans (roots b memberB d memberD)
  · intro name member
    simpa only [relabelRoots,relabelRoots_read] using formals name member
  · intro b member outside
    obtain ⟨original,originalMember,rfl⟩ := List.mem_map.mp member
    exact private_ original originalMember outside

/-- No inout formals means the parent relation does not constrain any private
root/cell coincidence. All visible scalar-cell mappings are retained verbatim. -/
def entryPair_relabelPrivateRoots (entries : EntryPair fn fn visible c d)
    (noInouts : inoutNames fn = []) (ρ : Nat → Nat)
    (injective : Function.Injective ρ)
    (bounded : ∀ root, root < d.state.nextCell → ρ root < d.state.nextCell) :
    EntryPair fn fn visible c (relabelRoots ρ d) where
  frozenReady := entries.frozenReady
  variantReady := relabelRoots_ready ρ entries.variantReady injective bounded
  parameterModes := rfl
  frozenBindings := entries.frozenBindings
  variantBindings := by
    intro b member
    obtain ⟨b,memberB,rfl⟩ := List.mem_map.mp member
    change (relabelFrameRoots ρ d.frame).binding b.decl.name = _
    rw [relabelRoots_binding,entries.variantBindings b memberB]
    rfl
  variantBufferDistinct := entries.variantBufferDistinct
  variantPrivateFresh := by
    intro caller member b owned private_ here outside
    obtain ⟨original,originalHere,rfl⟩ := List.mem_map.mp here
    exact entries.variantPrivateFresh caller member b owned original originalHere outside
  variantCallerBounds := entries.variantCallerBounds
  formals := by
    intro name member
    simpa only [relabelRoots,relabelRoots_read] using entries.formals name member
  buffers := entries.buffers
  constants := entries.constants
  cells := {
    owns := entries.cells.owns
    rename := entries.cells.rename
    injective := entries.cells.injective
    callers := entries.cells.callers
    inouts := by
      intro ns formal name member
      have named : name ∈ inoutNames fn := List.mem_flatMap.mpr ⟨.inout ns,formal,member⟩
      simp only [noInouts,List.not_mem_nil] at named
    bounds := entries.cells.bounds
    values := entries.cells.values
    publicOnly := entries.cells.publicOnly
    frozenSeparation := entries.cells.frozenSeparation
    variantSeparation := by
      intro b member cell owned mapped
      obtain ⟨b,memberB,rfl⟩ := List.mem_map.mp member
      exact entries.cells.variantSeparation b memberB cell owned mapped }
  aliases := by
    intro ns formal x member
    have named : x ∈ inoutNames fn := List.mem_flatMap.mpr ⟨.inout ns,formal,member⟩
    simp only [noInouts,List.not_mem_nil] at named
  memory := entries.memory

def Invocation.relabelPrivateRoots (i : Invocation q fn fn P)
    (noInouts : inoutNames fn = []) (ρ : Nat → Nat)
    (injective : Function.Injective ρ)
    (bounded : ∀ root, root < i.variant.state.nextCell → ρ root < i.variant.state.nextCell) :
    Invocation q fn fn P :=
  ⟨i.af,i.av,i.frozen,relabelRoots ρ i.variant,i.pre,
    entryPair_relabelPrivateRoots i.entries noInouts ρ injective bounded,i.same,i.contract,i.pools⟩

theorem effect_relabelRoots (ρ : Nat → Nat) {writes : Addr → Prop} (effect : Effect fn c d writes mutable) :
    Effect fn (relabelRoots ρ c) (relabelRoots ρ d) writes mutable := by
  obtain ⟨frame,callers,grows,fresh,outside,initialized,cells,params,delta,log,written⟩ := effect
  refine ⟨congrArg (relabelFrameRoots ρ) frame,callers,grows,fresh,outside,initialized,?_,?_,
    delta,log,written⟩
  · intro cell bound notHere
    apply cells cell bound
    intro b member
    exact notHere (relabelBindingRoots ρ b) (List.mem_map.mpr ⟨b,member,rfl⟩)
  · simpa only [relabelRoots,relabelRoots_read] using params

theorem sync_relabelPrivateRoots {writes : EntryInput → Config → Addr → Prop} (i : Invocation q fn fn P)
    (noInouts : inoutNames fn = []) (ρ : Nat → Nat)
    (injective : Function.Injective ρ)
    (bounded : ∀ root, root < i.variant.state.nextCell → ρ root < i.variant.state.nextCell)
    (paired : Sync writes mutable i c d) :
    Sync writes mutable (i.relabelPrivateRoots noInouts ρ injective bounded) c (relabelRoots ρ d) := by
  refine ⟨paired.control,paired.reached,?_,paired.memory,paired.frozenEffect,?_⟩
  · intro name
    simpa only [relabelRoots,relabelRoots_read] using paired.reads name
  · exact effect_relabelRoots ρ paired.variantEffect

#print axioms relabelRoots_ready
#print axioms entryPair_relabelPrivateRoots
#print axioms sync_relabelPrivateRoots
end S4Shape.Callee
