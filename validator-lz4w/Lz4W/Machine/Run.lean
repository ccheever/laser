import Lz4W.Machine.ABI
import Lz4W.Machine.Access
import Lz4W.Split.Assembly

/-! [inferred] Actual single steps and the assembly's run composition share one interface.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — compose safe paths without a replay assumption.
-/
namespace Lz4W.Machine
open Validator Arm64

theorem safe_zero (a : Args) (base ret : Addr) (s : State) : SafeRun a base ret s 0 := by
  intro j hj; omega

theorem safe_single {a : Args} {base ret : Addr} {s : State}
    (h : SafeStep a base ret s) : SafeRun a base ret s 1 := by
  intro j hj t ht
  have : j = 0 := by omega
  subst j
  have : s = t := Option.some.inj ht
  subst t
  exact h

theorem safe_cons {a : Args} {base ret : Addr} {s t : State} {n : Nat}
    (hstep : step s = some t) (h : SafeStep a base ret s) (ht : SafeRun a base ret t n) :
    SafeRun a base ret s (n+1) := by
  intro j hj u hu
  cases j with
  | zero => have he : s = u := Option.some.inj hu; subst u; exact h
  | succ j => exact ht j (by omega) u (by simpa [run, hstep] using hu)

theorem safe_snoc (c : Split.Context) {s t : State} {n : Nat}
    (hr : run n s = some t) (hs : SafeRun c.args c.base c.ret s n)
    (ht : SafeStep c.args c.base c.ret t) : SafeRun c.args c.base c.ret s (n+1) :=
  Split.safe_append c s t n 1 hr hs (safe_single ht)

theorem segment_step_at (c : Split.Context) (s : State) (hp : Placed c.base s.mem)
    (j : Nat) (i : Instr) (hi : Image.instructions[j]? = some i)
    (hpc : s.pc = Split.pc c j) (ha : AccessSafe c.args i s) :
    Split.Segment c s (exec i s) 1 where
  run := by simp [run, step_at hp j i hi hpc]
  safe := safe_single (safe_at c.contract hp j i hi hpc ha)
  frame := exec_frame (storesIn_of_accessSafe ha)
  abi := image_abi hi s

theorem run_frame_of_safe {a : Args} {base ret : Addr} {s t : State} {n : Nat}
    (hr : run n s = some t) (hs : SafeRun a base ret s n) : MemoryFrame a s t :=
  run_frame hr (runStoresIn_of_safeRun hs)

theorem run_abi_of_safe {a : Args} {base ret : Addr} {s t : State} {n : Nat}
    (hr : run n s = some t) (hs : SafeRun a base ret s n) : ABIFrame s t := by
  induction n generalizing s with
  | zero => cases hr; exact abi_refl _
  | succ n ih =>
    obtain ⟨_, j, _, i, hd, hi, _, _⟩ := hs 0 (by omega) s rfl
    have hstep : step s = some (exec i s) := by simp [step, hd]
    apply abi_trans (image_abi hi s)
    apply ih (by simpa [run, hstep] using hr)
    intro k hk u hu
    exact hs (k+1) (by omega) u (by simpa [run, hstep] using hu)

end Lz4W.Machine
