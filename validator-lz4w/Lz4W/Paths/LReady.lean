import Lz4W.Paths.LMargins
import Lz4W.Paths.LState

/-! [inferred] Successful literal guards establish both physical copy entries.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — checked literal extents.
-/
namespace Lz4W.Paths.L
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 800000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem writeX_other_x (s : State) (d : Reg) (v : Addr) (sp : Bool) (r : Fin 31)
    (hd : d.toNat < 31) (hr : r.val ≠ d.toNat) : (s.writeX d v sp).x r = s.x r := by
  simp [State.writeX,hd,hr]

theorem literal_ready (c : Context) (a : Abstract.State) (s : State) (token len : Nat)
    (h : LoopInv c .literalCopy a s) (hp : a.phase = .literalCopy token len)
    (hin : a.pos+len ≤ c.args.n) (hout : a.out.size+len ≤ c.args.cap) :
    ∃ t, Segment c s t 13 ∧ LiteralState c a t t 0 ∧
      t.pc = (if a.pos+len+32 ≤ c.args.n ∧ a.out.size+len+32 ≤ c.args.cap
        then pc c 77 else pc c 86) ∧ t.x 7 = BitVec.ofNat 64 len ∧
      t.x 10 = ptr c.args.dst (a.out.size+len) ∧
      t.x 11 = ptr c.args.src (a.pos+len) ∧
      (∀ r : Fin 31, r.val ∈ [1,3,4,5,6,16,17] → t.x r = s.x r) := by
  have hregs : tokenLength token len ∧ len ≤ Lz4Spec.maxBytes ∧
      s.x 6 = BitVec.ofNat 64 token ∧ s.x 7 = BitVec.ofNat 64 len := by
    simpa only [PhaseRegs,hp] using h.phaseRegs
  obtain ⟨hx0,hx1,hx2,hx3,hx4,hx5,hx16,hx17⟩ := h.scalars
  have hn : c.args.n < 2^64 := by have := h.limits.1; unfold Lz4Spec.maxBytes at this; omega
  have hc : c.args.cap < 2^64 := by have := h.limits.2; unfold Lz4Spec.maxBytes at this; omega
  have hpos : a.pos < 2^64 := by have := h.position; omega
  have ho : a.out.size < 2^64 := by have := h.capacity; omega
  have hri : s.x 1-s.x 0 = BitVec.ofNat 64 (c.args.n-a.pos) := by
    rw [hx1,hx0]; exact ptr_sub_ptr _ _ _ h.position hpos
  have hro : s.x 3-s.x 2 = BitVec.ofNat 64 (c.args.cap-a.out.size) := by
    rw [hx3,hx2]; exact ptr_sub_ptr _ _ _ h.capacity ho
  have hle0 : (s.x 7).toNat ≤ (s.x 1-s.x 0).toNat := by
    rw [hregs.2.2.2,hri]
    simp only [BitVec.toNat_ofNat]
    omega
  let u := execute [64,65,66] s
  have eu := inputGuard_eq s hle0
  have su := follows_segment c [64,65,66] s h.image (inputGuard_follows c s h.location)
  have upc : u.pc = pc c 67 := by
    change (execute _ s).pc = _
    rw [eu]
    change s.pc+12 = _
    rw [show s.pc = pc c 64 from h.location]
    simp [pc,ptr,BitVec.add_assoc]
  have ux (r : Fin 31) (hr : r.val ≠ 12) : u.x r = s.x r := by
    change (execute _ s).x r = _
    rw [eu]
    exact writeX_other_x s 12 _ false r (by decide) hr
  have hle1 : (u.x 7).toNat ≤ (u.x 3-u.x 2).toNat := by
    rw [ux 7 (by decide),ux 3 (by decide),ux 2 (by decide),hregs.2.2.2,hro]
    simp only [BitVec.toNat_ofNat]
    omega
  have ui := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint h.image su.frame
  let v := execute [67,68,69] u
  have ev := outputGuard_eq u hle1
  have sv := follows_segment c [67,68,69] u ui (outputGuard_follows c u upc)
  have vpc : v.pc = pc c 70 := by change (execute _ u).pc = _; rw [ev]; simp [upc,pc,ptr,BitVec.add_assoc]
  have vx (r : Fin 31) (hr : r.val ≠ 13) : v.x r = u.x r := by
    change (execute _ u).x r = _
    rw [ev]
    exact writeX_other_x u 13 _ false r (by decide) hr
  have vi := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint ui sv.frame
  let t := execute [70,71,72,73,74,75,76] v
  have et : t = marginState v := margins_eq v
  have st := follows_segment c [70,71,72,73,74,75,76] v vi (margins_follows c v vpc)
  have whole : Segment c s t 13 := segment_trans c s v t 6 7 (segment_trans c s u v 3 3 su sv) st
  have tm : t.mem = s.mem := by
    rw [et]
    change v.mem = s.mem
    change (execute _ u).mem = _
    rw [ev]
    change u.mem = s.mem
    change (execute _ s).mem = _
    rw [eu]
    rfl
  have tx (r : Fin 31) (h10 : r.val ≠ 10) (h11 : r.val ≠ 11)
      (h12 : r.val ≠ 12) (h13 : r.val ≠ 13) : t.x r = s.x r := by
    rw [et]
    simp only [marginState]
    simp [State.writeX,h10,h11,h12,h13,vx r h13,ux r h12]
  have v7 : v.x 7 = BitVec.ofNat 64 len := (vx 7 (by decide)).trans ((ux 7 (by decide)).trans hregs.2.2.2)
  have v12 : v.x 12 = BitVec.ofNat 64 (c.args.n-a.pos) := by
    rw [vx 12 (by decide)]
    change (execute _ s).x 12 = _
    rw [eu]
    change s.x 1-s.x 0 = _
    exact hri
  have v13 : v.x 13 = BitVec.ofNat 64 (c.args.cap-a.out.size) := by
    change (execute _ u).x 13 = _
    rw [ev]
    change u.x 3-u.x 2 = _
    rw [ux 3 (by decide),ux 2 (by decide)]
    exact hro
  have test := marginFlags_test v (c.args.n-a.pos) (c.args.cap-a.out.size) len
    v12 v13 v7 (by omega) (by omega) (by omega) (by omega)
  refine ⟨t,whole,?_,?_,(tx 7 (by decide) (by decide) (by decide) (by decide)).trans hregs.2.2.2,?_,?_,?_⟩
  · refine ⟨frame_trans h.frame whole.frame,?_,?_,?_,literalStable_refl t⟩
    · rw [tm]; exact literalMemory_zero c a s h.historyBytes
    · simpa only [Nat.add_zero] using (tx 0 (by decide) (by decide) (by decide) (by decide)).trans hx0
    · simpa only [Nat.add_zero] using (tx 2 (by decide) (by decide) (by decide) (by decide)).trans hx2
  · rw [et]
    simp only [marginState,test,decide_eq_true_eq,vpc]
    by_cases hg : a.pos+len+32 ≤ c.args.n ∧ a.out.size+len+32 ≤ c.args.cap
    · have hg' : len+32 ≤ c.args.n-a.pos ∧ len+32 ≤ c.args.cap-a.out.size := by omega
      simp [hg,hg',pc,ptr,BitVec.add_assoc]
    · have hg' : ¬(len+32 ≤ c.args.n-a.pos ∧ len+32 ≤ c.args.cap-a.out.size) := by omega
      simp [hg,hg',pc,ptr,BitVec.add_assoc]
  · rw [et]
    change v.x 2+v.x 7 = _
    rw [vx 2 (by decide),ux 2 (by decide),hx2,v7]
    simp [ptr,BitVec.ofNat_add,BitVec.add_assoc]
  · rw [et]
    change v.x 0+v.x 7 = _
    rw [vx 0 (by decide),ux 0 (by decide),hx0,v7]
    simp [ptr,BitVec.ofNat_add,BitVec.add_assoc]
  · intro r hr
    apply tx
    all_goals simp only [List.mem_cons,List.not_mem_nil,or_false] at hr; omega

end Lz4W.Paths.L
