-- @ref LLP 0049.017.014#chunk-contracts
import Cycle
namespace StageISA
open O2.ISA
set_option maxHeartbeats 1600000

-- No payload access on refusal. With zero length the grant is empty.
structure Rights (s : K) : Prop where
  write : s.mem.canWrite (s.x 4) 8
  access : accept s → canMove s.mem (s.x 0) (s.x 2) (len s/2)

theorem Rights.replace {s : K} {m : Mem} (r : Rights s) (stable : Stable s.mem m) :
    Rights {s with mem := m} := by
  refine ⟨(stable.write _ _).trans r.write,?_⟩
  intro ok i hi
  dsimp only
  rw [stable.read,stable.write]
  exact r.access ok i hi

def buffer (s : K) :=
  if accept s then moved (len s/2) (s.x 0) (s.x 2) s.mem else s.mem
def answer (s : K) : U := if accept s then 1 else 0

def Executes (w : List I) (pair : Bool) :=
  ∀ s : K, Rights s → ∃ t, Leg w 0 s none t ∧ Return pair s t (buffer s) (answer s)

theorem executes {w p} (head : Start w) (body : Copy w p) (adv : Advance w)
    (yes : Exit w 11 1) (no : Exit w 15 0) : Executes w p := by
  intro s rights
  obtain ⟨f,h⟩ := start head s
  let e := {s with flags := f}
  unfold buffer answer
  by_cases ok : accept s
  · rw [ite_eq_left ok] at h
    rw [ite_eq_left ok,ite_eq_left ok]
    by_cases zero : len s = 0
    · rw [ite_eq_left zero] at h
      obtain ⟨t,tail,out⟩ := finish yes p e rights.write
      rw [zero]
      exact ⟨t,h.next tail, out.frame,out.status,out.fixed,out.image⟩
    rw [ite_eq_right zero] at h
    have even := ok.2
    obtain ⟨n,nz⟩ : ∃ n, len s/2 = n+1 := ⟨len s/2-1,by omega⟩
    let c : Cursor := ⟨n+1,s.x 0,s.x 2,s.mem⟩
    have access := rights.access ok
    rw [nz] at access
    have live : Live p s c e := ⟨Nat.succ_pos _,show len s = 2*(n+1) by omega,
      rfl,rfl,rfl,kept.refl _ s,Stable.refl _,access,rights.write⟩
    obtain ⟨t,path,out⟩ := (loop w p s).run (checks body adv yes s) c e live
      s.mem (n+1) (Nat.le_refl _)
    change Return p s t (O2.drive step (n+2) c s.mem) 1 at out
    rw [nz,← drive _ _ _ _ s.mem]
    exact ⟨t,h.next path,out⟩
  rw [ite_eq_right ok] at h
  rw [ite_eq_right ok,ite_eq_right ok]
  obtain ⟨t,tail,out⟩ := finish no p e rights.write
  exact ⟨t,h.next tail,out.frame,out.status,out.fixed,out.image⟩

def words (a : Staging.Image) := a.words.map iv
structure Checked (a : Staging.Image) : Prop where
  fits : ∀ w ∈ a.words, w < 2^32
  arm : Executes (words a) a.pair

-- A caller can use either a path witness or progress for every successor.
-- Both refer to the initial LR and the same installed words.
def Returning (a : Staging.Image) (s t : K) :=
  Return a.pair s t (buffer s) (answer s) ∧ t.mem.read64 (s.x 4) = answer s ∧
    Loaded (words a) t.mem (uv a.base)

def Post (a : Staging.Image) (s : K) (q u : CPU) :=
  ∃ t, u = t.place q (s.x 30) ∧ Returning a s t

def Call (a : Staging.Image) (s t : K) : Prop :=
  Returning a s t ∧ ∀ q prog,
    Path prog (s.place q (uv a.base)) (t.place q (s.x 30)) ∧
    Arm64.StepReaches prog (Post a s q) (s.place q (uv a.base))

theorem installed {a s} (ok : Checked a) (r : Rights s) (code : Loaded (words a) s.mem (uv a.base)) :
    ∃ t, Call a s t := by
  obtain ⟨t,path,out⟩ := ok.arm s r
  have ret : Returning a s t :=
    ⟨out,by rw [out.image,read64Write],out.fixed.loaded _ code⟩
  refine ⟨t,ret,?_⟩
  intro q prog
  have p := path q prog _ code
  have lr := out.frame.2 30 (by decide) (by decide) (by decide) (by decide) (.inl (by decide))
  rw [show loc (uv a.base) 0 = uv a.base from BitVec.add_zero _,target,lr] at p
  exact ⟨p,p.reaches (.here ⟨t,rfl,ret⟩)⟩

end StageISA
