import S4Homes.Statements

/-!
[observed] Adapted from `validator/Validator/Lower/FragmentV1/Simulation/Boundary/Builder.lean`; S3 source stays unchanged.
[inferred] Builder framing records that later lowering only prepends to its
reverse instruction and metadata lists. This is syntax preservation, not an
execution invariant or a simulation assumption.
-- @ref LLP 0002.003#34-producers — preserve an already emitted prologue while lowering the body.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4.Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
set_option Elab.async false

structure Extends (s t : BuildState) : Prop where
  items : s.items.IsSuffix t.items
  nodes : s.nodes.IsSuffix t.nodes
  calls : s.calls.IsSuffix t.calls

theorem Extends.refl (s : BuildState) : Extends s s :=
  ⟨⟨[],rfl⟩,⟨[],rfl⟩,⟨[],rfl⟩⟩

theorem Extends.trans {s t u : BuildState} (h : Extends s t) (g : Extends t u) : Extends s u :=
  ⟨h.items.trans g.items, h.nodes.trans g.nodes, h.calls.trans g.calls⟩

def Growing (action : Build α) : Prop :=
  ∀ s value t, action.run s = .ok (value,t) → Extends s t

theorem growing_pure (value : α) : Growing (pure value) := by
  intro s v t h
  have he : (value,s) = (v,t) := Except.ok.inj h
  have ht := (Prod.mk.inj he).2
  subst t
  exact Extends.refl s

theorem growing_lift (action : LowerM α) : Growing (monadLift action : Build α) := by
  intro s v t h
  cases action with
  | error e => contradiction
  | ok value =>
    have he : (value,s) = (v,t) := Except.ok.inj h
    have ht := (Prod.mk.inj he).2
    subst t
    exact Extends.refl s

theorem growing_bind (action : Build α) (next : α → Build β)
    (ha : Growing action) (hn : ∀ value, Growing (next value)) : Growing (action >>= next) := by
  intro s value t h
  change (do let (v,middle) ← action.run s; (next v).run middle) = _ at h
  cases hh : action.run s with
  | error e => simp [hh, bind, Except.bind] at h
  | ok pair =>
    rcases pair with ⟨v,middle⟩
    simp only [hh, bind, Except.bind] at h
    exact (ha s v middle hh).trans (hn v middle value t h)

theorem growing_modify (f : BuildState → BuildState) (hf : ∀ s, Extends s (f s)) :
    Growing (modify f) := by
  intro s value t h
  have he : ((),f s) = (value,t) := Except.ok.inj h
  have ht := (Prod.mk.inj he).2
  subst t
  exact hf s

theorem growing_emit (item : Item) : Growing (emit item) := by
  apply growing_modify
  intro s
  exact ⟨⟨[item],rfl⟩,⟨[],rfl⟩,⟨[],rfl⟩⟩

theorem growing_fresh : Growing freshLabel := by
  intro s value t h
  have he : ("L"++toString s.fresh,{s with fresh := s.fresh+1}) = (value,t) := Except.ok.inj h
  have ht := (Prod.mk.inj he).2
  subst t
  exact ⟨⟨[],rfl⟩,⟨[],rfl⟩,⟨[],rfl⟩⟩

theorem growing_forIn (xs : List α) (init : β) (f : α → β → Build (ForInStep β))
    (hf : ∀ a b, Growing (f a b)) : Growing (forIn xs init f) := by
  induction xs generalizing init with
  | nil => exact growing_pure _
  | cons x xs ih =>
    rw [List.forIn_cons]
    apply growing_bind _ _ (hf x init)
    intro step
    cases step with
    | done value => exact growing_pure _
    | yield value => exact ih value

theorem growing_for (xs : List α) (f : α → Build Unit) (hf : ∀ a, Growing (f a)) :
    Growing (do for a in xs do f a) := by
  apply growing_bind _ _ ?_ (fun _ => growing_pure _)
  apply growing_forIn
  intro a b
  exact growing_bind _ _ (hf a) (fun _ => growing_pure _)

theorem growing_ins (instruction : Arm64.Instr) : Growing (ins instruction) := growing_emit _
theorem growing_mark (label : Label) : Growing (mark label) := growing_emit _

theorem growing_constant (dst : Arm64.Reg) (v : Addr) : Growing (constant dst v) := by
  unfold constant
  apply growing_bind _ _ (growing_ins _)
  intro _
  apply growing_bind _ _ ?_ (fun _ => growing_pure _)
  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
  apply growing_forIn
  intro k b
  split
  · exact growing_bind _ _ (growing_ins _) (fun _ => growing_pure _)
  · exact growing_pure _

theorem growing_move (dst src : Arm64.Reg) : Growing (move dst src) := growing_ins _
theorem growing_add (dst lhs rhs : Arm64.Reg) : Growing (addReg dst lhs rhs) := growing_ins _

theorem growing_memoryAt (load : Bool) (size : Arm64.Size) (rt base : Arm64.Reg) (offset : Nat) :
    Growing (memoryAt load size rt base offset) := by
  unfold memoryAt
  split
  · exact growing_ins _
  · exact growing_bind _ _ (growing_constant _ _) (fun _ =>
      growing_bind _ _ (growing_add _ _ _) (fun _ => growing_ins _))

theorem growing_slot (load : Bool) (reg : Arm64.Reg) (frame : FunctionFrame) (off : Nat) :
    Growing (slot load reg frame off) := growing_memoryAt _ _ _ _ _

theorem growing_normalize (reg : Arm64.Reg) (ty : Ty) : Growing (normalize reg ty) := by
  unfold normalize
  split
  · exact growing_ins _
  · exact growing_pure _

theorem growing_signed (reg : Arm64.Reg) (ty : Ty) (sign : Signedness) :
    Growing (signedExtend reg ty sign) := by
  unfold signedExtend
  split
  · exact growing_ins _
  · exact growing_pure _

theorem growing_throw (e : CompileError) : Growing (throw e : Build α) := by
  intro s value t h
  contradiction

attribute [local irreducible] Growing StateT.bind StateT.pure StateT.lift

theorem growing_readHome (options : LoweringOptions) (frame : FunctionFrame) (h : Home) (dst : Arm64.Reg) :
    Growing (readHome options frame h dst) := by
  unfold readHome
  repeat' first
    | exact growing_pure _
    | exact growing_move _ _
    | exact growing_memoryAt _ _ _ _ _
    | exact growing_slot _ _ _ _
    | exact growing_throw _
    | exact growing_lift _
    | apply growing_bind
    | (intro)
    | split

theorem growing_writeHome (options : LoweringOptions) (frame : FunctionFrame) (h : Home) (src : Arm64.Reg) :
    Growing (writeHome options frame h src) := by
  unfold writeHome
  repeat' first
    | exact growing_pure _
    | exact growing_move _ _
    | exact growing_memoryAt _ _ _ _ _
    | exact growing_slot _ _ _ _
    | exact growing_throw _
    | exact growing_lift _
    | apply growing_bind
    | (intro)
    | split

theorem growing_homePointer (frame : FunctionFrame) (h : Home) (dst : Arm64.Reg) :
    Growing (homePointer frame h dst) := by
  unfold homePointer
  split
  · exact growing_slot _ _ _ _
  · exact growing_bind _ _ (growing_constant _ _) (fun _ => growing_add _ _ _)

theorem growing_bufferPart (ctx : Context) (buffer : Name) (length : Bool) (dst : Arm64.Reg) :
    Growing (bufferPart ctx buffer length dst) := by
  unfold bufferPart
  repeat' first
    | exact growing_pure _
    | exact growing_emit _
    | exact growing_constant _ _
    | exact growing_slot _ _ _ _
    | exact growing_throw _
    | exact growing_lift _
    | apply growing_bind
    | (intro)
    | split

#print axioms growing_bind
#print axioms growing_constant
#print axioms growing_memoryAt
end Validator.Lower.FragmentV1.S4Homes.R4.Syntax
