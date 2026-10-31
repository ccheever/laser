import SDscan.Split.Quote.LimitHome

/-! [inferred] Reusable initialized numeric private words, stated for real
memory and real safe source loads.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — numeric provenance uses actual payloads and initialization.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def BoundHome (run : Run 2) (home : Nat) (state : FragmentV1Machine.State) : Prop :=
  state.initialized (run.a.frames+BitVec.ofNat 64 home) = true →
    (state.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 home) 8).toNat ≤ run.a.n

theorem BoundHome.initial (run : Run 2) (home : Nat) (extent : home+8 ≤ 25904) :
    BoundHome run home (sourceInitial run) := by
  intro initialized
  have inside : (privateFrameRegion lexerS3 run.a).Contains (run.a.frames+BitVec.ofNat 64 home) := by
    have nowrap := run.entry.frameNoWrap
    change run.a.frames.toNat+25904 ≤ 2^64 at nowrap
    have address := Lower.add_toNat run.a.frames home (by omega)
    change run.a.frames.toNat ≤ (run.a.frames+BitVec.ofNat 64 home).toNat ∧
      (run.a.frames+BitVec.ofNat 64 home).toNat < run.a.frames.toNat+25904
    rw [address]
    omega
  have absent := SClean.Split.Memory.Source.entry_frame_uninitialized run.a run.memory run.contract _ inside
  change entryInitialized lexerS3 run.a _ = true at initialized
  rw [absent] at initialized
  contradiction

theorem BoundHome.after_frame (run : Run 2) (home : Nat) (s t : FragmentV1Machine.State) (before : BoundHome run home s)
    (frame : ∀ byte, byte < 8 →
      t.machine.mem (run.a.frames+BitVec.ofNat 64 home+BitVec.ofNat 64 byte) = s.machine.mem (run.a.frames+BitVec.ofNat 64 home+BitVec.ofNat 64 byte) ∧
      t.initialized (run.a.frames+BitVec.ofNat 64 home+BitVec.ofNat 64 byte) = s.initialized (run.a.frames+BitVec.ofNat 64 home+BitVec.ofNat 64 byte)) : BoundHome run home t := by
  intro initialized
  have first : t.initialized (run.a.frames+BitVec.ofNat 64 home) = s.initialized (run.a.frames+BitVec.ofNat 64 home) := by simpa using (frame 0 (by decide)).2
  have known := before (first.symm.trans initialized)
  have equal := Lower.readLE_congr t.machine.mem s.machine.mem (run.a.frames+BitVec.ofNat 64 home) 8 (fun byte small => (frame byte small).1)
  exact Nat.le_trans (Nat.le_of_eq (congrArg BitVec.toNat equal)) known

theorem BoundHome.store (run : Run 2) (home : Nat) (state : FragmentV1Machine.State)
    (frame : state.machine.x 6 = run.a.frames) (q : Fin 31) (bound : (state.machine.x q).toNat ≤ run.a.n) :
    BoundHome run home (Word.exec (.memory false .x (Recipe.reg q) 6 (.offset (BitVec.ofNat 64 home))) state) := by
  intro _initialized
  have value := SPromote.Ghost.spilled_value state.machine q home
  rw [frame] at value
  exact Nat.le_trans (Nat.le_of_eq (congrArg BitVec.toNat value)) bound

theorem BoundHome.load (run : Run 2) (home : Nat) (state : FragmentV1Machine.State)
    (frame : state.machine.x 6 = run.a.frames) (q : Fin 31) (before : BoundHome run home state)
    (safe : Word.Safe [.memory true .x (Recipe.reg q) 6 (.offset (BitVec.ofNat 64 home))] state) :
    ((Word.exec (.memory true .x (Recipe.reg q) 6 (.offset (BitVec.ofNat 64 home))) state).machine.x q).toNat ≤ run.a.n := by
  have permission := safe.1 ⟨true,state.machine.x 6+BitVec.ofNat 64 home,8⟩ (by simp [Lower.accesses,Arm64.address,Arm64.State.readX,Arm64.Size.bytes])
  obtain ⟨_nowrap,_region,_found,_regionNoWrap,_start,_end,initialized⟩ := permission
  have first : state.initialized (state.machine.x 6+BitVec.ofNat 64 home) = true := by
    simpa only [BitVec.add_zero] using initialized 0 (by change (0 : Nat) < 8; decide)
  rw [frame] at first
  have known := before first
  have loaded := SShape.Split.Control.load_register state.machine .x q (6 : Fin 31) (.offset (BitVec.ofNat 64 home)) trivial (by decide) q
  have value : (Word.exec (.memory true .x (Recipe.reg q) 6 (.offset (BitVec.ofNat 64 home))) state).machine.x q = state.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 home) 8 := by
    simpa [Word.exec,Arm64.address,Recipe.read_reg,Arm64.State.readX,Arm64.Size.bytes,frame,BitVec.setWidth_eq,
      show Recipe.reg (6 : Fin 31) = (6 : Reg) from rfl] using loaded
  rw [value]
  exact known

theorem other_private_scope (run : Run 2) (home : Nat) (alignment : home%8 = 0) (extent : home+8 ≤ 25904)
    (off : Addr) (offAlignment : off.toNat%8 = 0) (offExtent : off.toNat+8 ≤ 25904) (different : off ≠ BitVec.ofNat 64 home) :
    SPromote.Scope.Outside run.a.frames [home] (run.a.frames+off) 8 := by
  let slot : Fin 3238 := ⟨off.toNat/8,by omega⟩
  have numeric : 8*slot.val = off.toNat := by dsimp only [slot]; omega
  have encoding : BitVec.ofNat 64 (8*slot.val) = off := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  rw [←encoding]
  apply SPromote.Scope.direct_slot run.a.frames 3238 [home] run.entry.frameNoWrap
    (by
      intro offset mem
      have same : offset = home := by simpa using mem
      exact same ▸ alignment)
    (by
      intro offset mem
      have same : offset = home := by simpa using mem
      exact same ▸ extent) slot
  intro mem
  have same : 8*slot.val = home := by simpa using mem
  apply different
  rw [←encoding,same]

end SDscan.Split.Quote
