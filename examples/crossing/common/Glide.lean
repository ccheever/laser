-- @ref LLP 0049.017.014#chunk-contracts
import Window

namespace Glide
open Route Wide Masks Chunks ByteLeaf ScanLaw

abbrev Good (k : Mode) (xs : List UInt8) := ∀ b ∈ xs, allowed k b

def Cursor (k : Mode) (r : Regs) (a : Word) (n t : Nat) :=
  match k with
  | .mixed => r 0 = a ∧ r 8 = idx n ∧ r 10 = idx (n+t-16) ∧ low (r 4) = idx (n+t)
  | .delegate => r 0 = a+idx n ∧ r 1 = idx t ∧ r 2 = idx (n+t)

def Summary (k : Mode) (b : Bank) (pre : List UInt8) :=
  k = .mixed → (Clean (b.q 19) ↔ ∀ c ∈ pre, c < 128)

structure Stable (k : Mode) (a : Word) (pre rest : List UInt8) (r : Regs) (b : Bank) : Prop where
  constants : b.q 16 = fill 32 ∧ b.q 17 = fill 34 ∧ b.q 18 = fill 92
  cursor : Cursor k r a pre.length rest.length
  summary : Summary k b pre
  passed : Good k pre
  grant : b.permits = within a (pre.length+rest.length)

structure Inv (k : Mode) (a : Word) (pre rest : List UInt8) (s : State) (b : Bank) : Prop
    extends Stable k a pre rest s.r b where
  reads : b.log = visits a pre []

theorem points {k a pre rest s b} (inv : Inv k a pre rest s b) :
    pointer k s = a+idx pre.length := by
  have cur := inv.cursor
  cases k
  · change s.r 0 + s.r 8 = _; rw [cur.1,cur.2.1]
  · exact cur.1

theorem sub16 (n : Nat) (big : 16 ≤ n) : idx n - 16 = idx (n-16) := by
  have h : idx n = idx (n-16) + 16 := by
    conv => lhs;rw [←Nat.sub_add_cancel big]
    rw [idx,BitVec.ofNat_add];rfl
  rw [h,BitVec.add_sub_cancel]

theorem enter {k : Mode} {s : State} {xs : List UInt8} {q : Nat → Q}
    (length : len k s = idx xs.length) (big : 16 ≤ xs.length) (size : xs.length < 2^31) :
    Inv k (s.r 0) [] xs (start k s) (ready k ⟨q,[],within (s.r 0) xs.length⟩) := by
  refine ⟨⟨?_,?_,?_,by simp [Good],?_⟩,?_⟩
  · cases k <;> exact ⟨rfl,rfl,rfl⟩
  · cases k
    · change low (s.r 4) = idx xs.length at length
      have adjust : low (s.r 4-16) = idx (xs.length-16) := by
        have h : low (s.r 4-16) = low (low (s.r 4)-16) := by
          simp only [low,BitVec.sub_eq_add_neg,BitVec.setWidth_add _ _ (by decide : 32 ≤ 64),
            BitVec.setWidth_setWidth (by decide : ¬(64 < 32 ∧ 64 < 32)),BitVec.setWidth_eq]
        rw [h,length,sub16 _ big,smallLow (by omega)]
      exact ⟨rfl,rfl,by rw [List.length_nil,Nat.zero_add];exact adjust,by rw [List.length_nil,Nat.zero_add];exact length⟩
    · change s.r 1 = idx xs.length at length
      exact ⟨by simp [start,init,State.set,idx],length,by rw [List.length_nil,Nat.zero_add];exact length⟩
  · rintro rfl
    exact ⟨by simp,fun _ _ => (show (0 : UInt8) < 128 by decide)⟩
  · rw [List.length_nil,Nat.zero_add];cases k <;> rfl
  · cases k <;> rfl

theorem permitted {k a pre rest s b} (inv : Inv k a pre rest s b)
    (range : a.toNat + (pre.length+rest.length) < 2^64) (full : 16 ≤ rest.length) :
    b.permits (pointer k s) 16 = true := by
  rw [inv.grant,points inv]
  have eq : (a + idx pre.length).toNat = a.toNat+pre.length := by
    rw [BitVec.toNat_add,small (by omega),Nat.mod_eq_of_lt (by omega)]
  simp only [within,eq,Bool.and_eq_true,decide_eq_true_eq]
  omega

def body (k : Mode) (m : Journal.Memory) (s : State) (b : Bank) :=
  painted k (fetchQ m b 0 (pointer k s))

def moved (k : Mode) (s : State) (t : Bank) :=
  s.set (out k) (moveD (t.q 1))

theorem probe {k a pre rest s b} (inv : Inv k a pre rest s b)
    {m} (view : View (ByteView.read m) (a+idx pre.length) rest) (full : 16 ≤ rest.length) :
    let t := body k m s b
    let u := moved k s t
    let v := load m (a+idx pre.length)
    Stable k a pre rest u.r t ∧ t.log = visits a (pre++rest.take 16) [] ∧
      u.r (out k) = result k v ∧ (u.r (out k) = 0 ↔ Good k (rest.take 16)) ∧
      (k = .mixed → t.q 0 = v) := by
  dsimp only
  have pos := points inv
  have stay : Stable k a pre rest (moved k s (body k m s b)).r (body k m s b) := by
    cases k <;> exact ⟨inv.constants,inv.cursor,inv.summary,inv.passed,inv.grant⟩
  refine ⟨stay,?_,?_⟩
  · rw [Window.join,←Window.window view full,←inv.reads,body,pos]
    cases k <;> rfl
  have eq : (moved k s (body k m s b)).r (out k) = result k (load m (a+idx pre.length)) := by
    have eqn : (moved k s (body k m s b)).r (out k) =
        moveD (shrink (paint k (b.q 16) (b.q 17) (b.q 18) (load m (pointer k s)))) := by
      cases k <;> rfl
    rw [eqn,pos,inv.constants.1,inv.constants.2.1,inv.constants.2.2];rfl
  refine ⟨eq,?_,?_⟩
  · rw [eq,dispatch,Window.window view full]
  · rintro rfl
    rw [body,pos];rfl

theorem step {k a pre rest} {u : State} {t : Bank} (st : Stable k a pre rest u.r t)
    (reads : t.log = visits a (pre++rest.take 16) [])
    (lanes : k = .mixed → List.ofFn (t.q 0) = rest.take 16)
    (pass : Good k (rest.take 16)) (size : pre.length + rest.length < 2^31)
    (full : 16 ≤ rest.length) :
    Inv k a (pre++rest.take 16) (rest.drop 16) (plus k u) (Chunks.merge k t) := by
  have ct : (pre++rest.take 16).length = pre.length + 16 := by
    simp [Nat.min_eq_left full]
  have total : (pre++rest.take 16).length + (rest.drop 16).length = pre.length + rest.length := by
    rw [ct,List.length_drop];omega
  refine ⟨⟨?_,?_,?_,?_,?_⟩,?_⟩
  · cases k <;> exact st.constants
  · have cur := st.cursor
    cases k
    · obtain ⟨x,y,z,w⟩ := cur
      unfold Cursor
      rw [total,ct]
      refine ⟨x,?_,z,w⟩
      change low (u.r 8 + 16) = _
      rw [y,←show idx (pre.length+16) = idx pre.length + 16 from BitVec.ofNat_add ..,
        smallLow (by omega)]
    · obtain ⟨x,y,z⟩ := cur
      unfold Cursor
      rw [total,ct,List.length_drop]
      refine ⟨?_,?_,z⟩
      · change u.r 0+16 = _
        rw [x]; exact Window.shift _ _ 16
      · change u.r 1 - 16 = _
        rw [y,sub16 _ full]
  · rintro rfl
    change Clean (Wide.zip .union (t.q 19) (t.q 0)) ↔ _
    rw [Masks.merge,st.summary rfl,List.forall_mem_append,←lanes rfl]
    apply and_congr_right
    intro _
    constructor
    · intro good b mem
      obtain ⟨i,rfl⟩ := List.mem_ofFn.mp mem
      exact good i
    · exact fun good i => good _ (List.mem_ofFn.mpr ⟨i,rfl⟩)
  · exact List.forall_mem_append.mpr ⟨st.passed,pass⟩
  · rw [total]; cases k <;> exact st.grant
  · cases k <;> exact reads

def shortExit (k : Mode) (r : Regs) :=
  match k with
  | .mixed => low (r 10) < low (r 8)
  | .delegate => r 1 < 16

theorem short {k a pre rest s b} (h : Inv k a pre rest s b)
    (size : pre.length + rest.length < 2^31) (moved16 : 16 ≤ pre.length) :
    Glide.shortExit k s.r ↔ rest.length < 16 := by
  have cur := h.cursor
  cases k
  · simp only [Glide.shortExit]
    rw [cur.2.2.1,cur.2.1,smallLow (by omega),smallLow (by omega),
      BitVec.lt_def,small (by omega),small (by omega)]
    omega
  · simp only [Glide.shortExit]
    rw [cur.2.1,BitVec.lt_def,small (by omega)]
    rfl

theorem smallBatch {a pre rest s b} (h : Inv .delegate a pre rest s b)
    (size : pre.length + rest.length < 2^31) :
    s.r 1 < 64 ↔ rest.length < 64 := by
  rw [h.cursor.2.1,BitVec.lt_def,small (by omega)]
  rfl

end Glide
