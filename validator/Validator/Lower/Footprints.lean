import Validator.Lower.AccessTrace
import Validator.Lower.ProgramCounter

/-!
[inferred] Source footprints are transferred to each actual native data access.
Literal constants need a distinct image-region contract and are excluded here.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — buffer-address safety.
-/
namespace Validator.Lower
set_option maxRecDepth 8192
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def Span (r : Region) (addr : Addr) (bytes : Nat) : Prop :=
  ∀ k, k < bytes → r.Contains (addr+BitVec.ofNat 64 k)

def Footprint (a : Showcase.Spec.Args) (i : Showcase.Instr) (s : Showcase.State) : Prop :=
  match i with
  | .load w _ r => Span (sourceRegion a) (s.x r) w.bytes
  | .vload _ r => Span (sourceRegion a) (s.x r) 16
  | .store w _ r => Span (outputRegion a) (s.x r) w.bytes
  | .vstore _ r => Span (outputRegion a) (s.x r) 16
  | .vconst .. => False
  | _ => True

def Footprints (a : Showcase.Spec.Args) : Showcase.Stmt → Showcase.State → Prop
  | .skip,_ => True
  | .inst i,s => Footprint a i s
  | .seq p q,s => Footprints a p s ∧ Footprints a q (eval p s)
  | .ite c p q,s => if c.eval s then Footprints a p s else Footprints a q s
  | .while ..,_ => False

@[simp] theorem safe_append (a : Showcase.Spec.Args) (xs ys : List Arm64.Instr) (s : Arm64.State) :
    SafePath a (xs++ys) s ↔ SafePath a xs s ∧ SafePath a ys (execList xs s) := by
  induction xs generalizing s with
  | nil => simp [SafePath]
  | cons i xs ih => simp [SafePath,ih,and_assoc]

theorem lower_safe (a : Showcase.Spec.Args) (i : Showcase.Instr) (s : Arm64.State)
    (h : Footprint a i (view s)) : SafePath a (lower i) s := by
  cases i with
  | bin op d r b => cases op <;> cases b <;> simp [lower,logic,SafePath,accesses]
  | mov d b => cases b <;> simp [lower,SafePath,accesses]
  | vbin op d r b => cases op <;> simp [lower,SafePath,accesses]
  | vshr d r k => by_cases hk : k.val = 0 <;> simp [lower,hk,SafePath,accesses]
  | load w d r =>
    cases w <;> simpa [lower,SafePath,accesses,Allowed,Footprint,Span,Arm64.address,
      Showcase.Width.bytes,Arm64.Size.bytes] using h
  | store w d r =>
    cases w <;> simpa [lower,SafePath,accesses,Allowed,Footprint,Span,Arm64.address,
      Showcase.Width.bytes,Arm64.Size.bytes] using h
  | vload d r => simpa [lower,SafePath,accesses,Allowed,Footprint,Span,Arm64.address,Arm64.Size.bytes] using h
  | vstore d r => simpa [lower,SafePath,accesses,Allowed,Footprint,Span,Arm64.address,Arm64.Size.bytes] using h
  | vconst d v => contradiction
  | _ => simp [lower,SafePath,accesses,cmp]

@[simp] theorem safe_head (a : Showcase.Spec.Args) (c : Showcase.Cond) (off : Addr) (s : Arm64.State) :
    SafePath a [cmp c,.branchCond (condCode c.op ^^^ 1#4) off] s := by simp [SafePath,accesses,cmp]
@[simp] theorem safe_jump (a : Showcase.Spec.Args) (off : Addr) (s : Arm64.State) :
    SafePath a [.branch false off] s := by simp [SafePath,accesses]
@[simp] theorem safe_nil (a : Showcase.Spec.Args) (s : Arm64.State) : SafePath a [] s := trivial

theorem trace_safe (a : Showcase.Spec.Args) (p : Showcase.Stmt) (hp : loopFree p = true)
    (s : Arm64.State) (h : Footprints a p (view s)) : SafePath a (trace p s) s := by
  induction p generalizing s with
  | skip => trivial
  | inst i => exact lower_safe a i s h
  | seq p q ip iq =>
    have hs : loopFree p = true ∧ loopFree q = true := by simpa [loopFree] using hp
    rw [trace,safe_append]
    exact ⟨ip hs.1 s h.1, iq hs.2 _ (by simpa [trace_semantics p hs.1] using h.2)⟩
  | ite c yes no iy ino =>
    have hs : loopFree yes = true ∧ loopFree no = true := by simpa [loopFree] using hp
    by_cases hn : isSkip no = true
    · rw [trace]
      simp only [hn,↓reduceIte]
      rw [safe_append]
      refine ⟨safe_head _ _ _ _,?_⟩
      cases hc : c.eval (view s) with
      | false => simp [hc,SafePath]
      | true =>
        simp only [hc,↓reduceIte]
        apply iy hs.1
        rw [head_view]
        simpa only [Footprints,hc,↓reduceIte] using h
    · rw [trace]
      simp only [hn,Bool.false_eq_true,↓reduceIte]
      rw [safe_append]
      refine ⟨safe_head _ _ _ _,?_⟩
      cases hc : c.eval (view s) with
      | false =>
        simp only [hc,Bool.false_eq_true,↓reduceIte]
        apply ino hs.2
        rw [head_view]
        simpa only [Footprints,hc,Bool.false_eq_true,↓reduceIte] using h
      | true =>
        simp only [hc,↓reduceIte]
        rw [safe_append]
        refine ⟨?_,safe_jump _ _ _⟩
        apply iy hs.1
        rw [head_view]
        simpa only [Footprints,hc,↓reduceIte] using h
  | «while» => contradiction

def MemorySafeRun (a : Showcase.Spec.Args) (s : Arm64.State) (n : Nat) (u : Arm64.State) : Prop :=
  ∃ events, runTrace n s = some (u,events) ∧ ∀ e ∈ events, Allowed a e

theorem safe_runTrace (a : Showcase.Spec.Args) (xs : List Arm64.Instr) (s : Arm64.State)
    (hf : Fetches xs s) (hs : SafePath a xs s) : MemorySafeRun a s xs.length (execList xs s) := by
  induction xs generalizing s with
  | nil => exact ⟨[],rfl,by simp⟩
  | cons i xs ih =>
    obtain ⟨events,he,hgood⟩ := ih (Arm64.exec i s) hf.2 hs.2
    refine ⟨accesses i s ++ events,?_,?_⟩
    · simp [runTrace,stepTrace,hf.1,he]
    · intro e hm
      rcases List.mem_append.mp hm with hleft | hright
      · exact hs.1 e hleft
      · exact hgood e hright

#print axioms lower_safe
#print axioms trace_safe
end Validator.Lower
