-- @ref LLP 0049.019.004#one-proof-for-generated-blocks
-- @ref LLP 0049.019.004#carry-a-nested-edit-to-paired-stores
import ArmBlock
namespace ArmBlock
set_option maxHeartbeats 2000000
set_option maxRecDepth 8192

-- The author supplies the permitted clobbers. The checker proves that
-- every other register survives, even across arbitrary mid-block joins.
structure Frame where
  scalar : Nat → Bool
  vector : Nat → Bool
  flags : Bool

def Frame.permits (f : Frame) : Action → Bool
  | .nop => true
  | .loadPost d e _ | .loadWW d e _ _ => f.scalar d && f.scalar e
  | .longPairs d _ | .addDouble d _ _ | .sumDouble d _ | .dupLast d _ => f.vector d
  | .copyWide d _ | .lowDouble d _
  | .keepWord d _ _ | .mov d _ | .copy d _ | .clz d _ | .shr d _ _ | .add _ d _ _ | .sub _ d _ _
  | .adr d _ | .select _ d _ _ _ | .csneg d _ _ _ | .csinc d _ _ _ | .load d _ _
  | .lowLane d _ | .and32 d _ _ => f.scalar d
  | .orShift d _ _ _ => f.scalar d
  | .adds32 d _ _ | .subs32 d _ _ => f.scalar d && f.flags
  | .insertDouble d _ _ | .transposeEven d _ _ | .table d _ _
  | .dup d _ | .vectorCmp _ d _ _ | .vectorAdd d _ _ | .sum d _ | .loadQ d _ _ =>
    f.vector d
  | .loadQQ d e _ _ => f.vector d && f.vector e
  | .cmp .. | .cmpExtended .. | .ccmp .. => f.flags
  | .store .. => true

def Frame.allow (f : Frame) : Option Op → Bool
  | some (.act a) => f.permits a
  | some (.loadByte d _ _) => f.scalar d
  | some (.storePost _ a _) => f.scalar a
  | some _ => true
  | none => false

def Frame.check (f : Frame) (ws : Words) :=
  (List.range ws.length).all fun pc => f.allow (fetch ws pc)

def Frame.kept (f : Frame) (s t : State) :=
  (∀ j, f.scalar j = false → t.r j = s.r j) ∧
  (∀ j, f.vector j = false → t.v j = s.v j) ∧ (f.flags = false → t.f = s.f)

variable {f : Frame} {s t u : State} {ws : Words} {e : Env} {pc to last : Nat}

theorem Frame.kept.chain (a : f.kept s t) (b : f.kept t u) : f.kept s u :=
  ⟨fun j h => (b.1 j h).trans (a.1 j h),
   fun j h => (b.2.1 j h).trans (a.2.1 j h),
   fun h => (b.2.2 h).trans (a.2.2 h)⟩

theorem scalarSet {d : Nat} (h : f.scalar d = true) (k : Nat) : f.kept s (s.set d k) := by
  refine ⟨?_, fun _ _ => rfl, fun _ => rfl⟩
  intro j a
  have ne : j ≠ d := by intro eq; subst j; simp [h] at a
  simp [State.set, ne]

theorem vectorSet {d : Nat} (h : f.vector d = true) (k : Vec) : f.kept s (s.vec d k) := by
  refine ⟨fun _ _ => rfl, ?_, fun _ => rfl⟩
  intro j a
  have ne : j ≠ d := by intro eq; subst j; simp [h] at a
  simp [State.vec, ne]

theorem Frame.action {a : Action} (ok : f.permits a = true) (h : exec e pc s a = some t) :
    f.kept s t := by
  cases a <;> simp only [exec, Option.bind_eq_bind, Option.pure_def, Option.bind_eq_some_iff,
    Option.some.injEq] at h <;> simp only [permits, Bool.and_eq_true] at ok
  all_goals try subst t; first | exact scalarSet ok _ | exact vectorSet ok _ |
    exact ⟨fun _ _ => rfl,fun _ _ => rfl,by simp [ok]⟩
  case adds32 | subs32 =>
    subst t
    exact (scalarSet ok.1 _).chain ⟨fun _ _ => rfl,fun _ _ => rfl,by simp [ok.2]⟩
  case loadPost =>
    obtain ⟨_,_,rfl⟩ := h
    exact (scalarSet ok.1 _).chain (scalarSet ok.2 _)
  case loadWW =>
    obtain ⟨_,_,_,_,rfl⟩ := h
    exact (scalarSet ok.1 _).chain (scalarSet ok.2 _)
  case load => obtain ⟨_,_,rfl⟩ := h; exact scalarSet ok _
  case loadQ => obtain ⟨_,_,rfl⟩ := h; exact vectorSet ok _
  case loadQQ =>
    obtain ⟨_,_,_,_,rfl⟩ := h
    exact (vectorSet ok.1 _).chain (vectorSet ok.2 _)
  case store => obtain ⟨_,_,rfl⟩ := h; exact ⟨fun _ _ => rfl,fun _ _ => rfl,fun _ => rfl⟩

theorem Frame.permittedStep {a : Op} (ok : f.allow (some a) = true)
    (h : next e pc s a = some (to,t)) : f.kept s t := by
  cases a <;> simp only [next, Option.map_eq_some_iff, Option.bind_eq_bind,
    Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq, Prod.mk.injEq] at h
  case act => obtain ⟨_,ha,_,rfl⟩ := h; exact action ok ha
  case indirect =>
    obtain ⟨_,_,_,rfl⟩ := h
    exact ⟨fun _ _ => rfl,fun _ _ => rfl,fun _ => rfl⟩
  case ret | loadByte | storePost | output64 | pairStore | pairStoreW => contradiction
  all_goals obtain ⟨_,rfl⟩ := h; exact ⟨fun _ _ => rfl,fun _ _ => rfl,fun _ => rfl⟩

theorem Frame.permission {a : Op} (check : f.check ws = true)
    (fetches : fetch ws pc = some a) : f.allow (some a) = true := by
  have b : pc < ws.length := by
    apply Classical.byContradiction
    intro bad
    simp [fetch, List.getElem?_eq_none (Nat.le_of_not_lt bad)] at fetches
  have ok := List.all_eq_true.mp check pc (List.mem_range.mpr b)
  rw [fetches] at ok
  exact ok

theorem Frame.step {a : Op} (check : f.check ws = true)
    (fetches : fetch ws pc = some a) (h : next e pc s a = some (to,t)) : f.kept s t :=
  permittedStep (permission check fetches) h

theorem Frame.preserved (check : f.check ws = true) (r : Runs ws e pc s last u) :
    f.kept s u := by
  induction r with
  | same => exact ⟨fun _ _ => rfl,fun _ _ => rfl,fun _ => rfl⟩
  | step read h _ ih => exact (step check read h).chain ih
end ArmBlock
