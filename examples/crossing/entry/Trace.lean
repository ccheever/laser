-- @ref LLP 0049.019.005#endpoints-and-a-concrete-execution
import Path
namespace ArmBlock.Trace
open Laser.Portable

-- A reflected test for a concrete execution. All success facts must
-- go through sound below. In particular the checker has no oracle for
-- the contents of memory after a store.
abbrev Test := Env → Nat → State → Writes → Bool

def plain (e : Env) (pc : Nat) (s : State) (go : Test) (op : Op) : Bool :=
  match next e pc s op with
    | none => false
    | some (k,t) => go e k t []

def step (e : Env) (pc : Nat) (s : State) (go : Test) : Op → Bool
  | .pairStore d b a off =>
    let p := off.get s (s.r a)
    let w := Edit.pair p (s.v d) (s.v b)
    decide (s.result = none ∧ p%4 = 0 ∧ p+32 ≤ 18446744073709551616) &&
      go (Edit.replay e w) (pc+1) s w
  | .pairStoreW d b a off =>
    let p := off.get s (s.r a)
    let w := Edit.pairW p (s.r d) (s.r b)
    decide (s.result = none ∧ p%4 = 0 ∧ p+8 ≤ 18446744073709551616) &&
      go (Edit.replay e w) (pc+1) s w
  | .storePost d a off =>
    let w := [(s.r a,s.low d)]
    decide (s.result = none ∧ s.r a%4 = 0 ∧ s.r a+4 ≤ 18446744073709551616) &&
      go (Edit.replay e w) (pc+1) (s.set a (off.get s (s.r a))) w
  | op => plain e pc s go op

theorem implies {e pc s go op} (h : step e pc s go op = true) :
    Path.step e pc s (fun m k t w => go m k t w = true) op := by
  have other (o : Op) :
      plain e pc s go o = true →
        Path.ordinary e pc s (fun m k t w => go m k t w = true) o := by
    unfold Path.ordinary plain
    cases next e pc s o with
    | none => intro bad; contradiction
    | some st => cases st; exact id
  cases op with
  | pairStore | pairStoreW | storePost =>
    simp only [step,Bool.and_eq_true,decide_eq_true_eq] at h
    exact ⟨h.1.1,h.1.2.1,h.1.2.2,h.2⟩
  | _ => simp only [step,Path.step] at h ⊢; exact other _ h

-- @ref LLP 0049.019.005#find-proof-locations-by-name
-- A cut can be a label, a return or a publication. A missing
-- instruction never counts, even if the caller accepts any state.
abbrev Cut := Nat → Op → Bool
def label (target : Nat) : Cut := fun k _ => k == target

def seek (ws : Words) (stop : Cut) (post : Test) : Nat → Bool → Test
  | 0, _, _, _, _, _ => false
  | n+1, ready, e, pc, s, acc =>
    match fetch ws pc with
    | none => false
    | some op =>
      if ready && stop pc op then post e pc s acc
      else step e pc s (fun m k t w => seek ws stop post n true m k t (acc++w)) op

-- Pin a single transition, including its memory. An arbitrary Runs
-- prefix would allow a step to skip the very cut we want to witness.
def target (e : Env) (k : Nat) (t : State) (v : Writes) :=
  fun (m : Env) (j : Nat) (u : State) (w : Writes) =>
    j = k ∧ u = t ∧ w = v ∧ m = Edit.replay e v

theorem pin {e pc s op go} (h : Path.step e pc s go op) :
    ∃ k t v, Path.step e pc s (target e k t v) op ∧ go (Edit.replay e v) k t v := by
  have plainStep (a : Op) (ok : Path.ordinary e pc s go a) :
      ∃ k t v, Path.ordinary e pc s (target e k t v) a ∧ go (Edit.replay e v) k t v := by
    unfold Path.ordinary at *
    split at ok
    · contradiction
    · rename_i k t tr
      exact ⟨k,t,[],⟨rfl,rfl,rfl,rfl⟩,ok⟩
  cases op with
  | pairStore | pairStoreW | storePost =>
    obtain ⟨empty,align,bound,go⟩ := h
    exact ⟨_,_,_,⟨empty,align,bound,rfl,rfl,rfl,rfl⟩,go⟩
  | _ => simp only [Path.step] at h ⊢; exact plainStep _ h

inductive First (ws : Words) (stop : Cut) :
    Bool → Env → Nat → State → Writes → Nat → State → Prop where
  | here : fetch ws pc = some op → stop pc op = true → First ws stop true e pc s [] pc s
  | more : fetch ws pc = some op → (ready && stop pc op) = false →
      Path.step e pc s (target e k t v) op →
      First ws stop true (Edit.replay e v) k t w j u →
      First ws stop ready e pc s (v++w) j u

theorem First.run {ws stop ready e pc s w j u} (h : First ws stop ready e pc s w j u) :
    Edit.Runs ws e pc s w j u := by
  induction h with
  | here => exact .same
  | more f _ step _ ih =>
    obtain ⟨_,_,_,one,rfl,rfl,rfl,_⟩ := Path.consume f step
    exact one.thenRun ih

theorem First.arrived {ws stop ready e pc s w j u} (h : First ws stop ready e pc s w j u) :
    ∃ op, fetch ws j = some op ∧ stop j op = true := by
  induction h with
  | here f ok => exact ⟨_,f,ok⟩
  | more _ _ _ _ ih => exact ih

theorem sound {ws stop post n ready e pc s acc}
    (h : seek ws stop post n ready e pc s acc = true) :
    ∃ k t w, First ws stop ready e pc s w k t ∧ post (Edit.replay e w) k t (acc++w) = true := by
  induction n generalizing ready e pc s acc with
  | zero => contradiction
  | succ n ih =>
    rw [seek] at h
    cases f : fetch ws pc with
    | none => rw [f] at h; contradiction
    | some a =>
      rw [f] at h
      dsimp only at h
      split at h
      · rename_i matchCut
        obtain ⟨rfl,cut⟩ := Bool.and_eq_true _ _ |>.mp matchCut
        exact ⟨pc,s,[],.here f cut,by rw [List.append_nil]; exact h⟩
      · rename_i miss
        obtain ⟨k,t,v,one,go⟩ := pin (implies h)
        obtain ⟨j,u,w,q,done⟩ := ih go
        exact ⟨j,u,_,.more f (Bool.eq_false_iff.mpr miss) one q,
          by rw [Edit.replay_append,← List.append_assoc]; exact done⟩

def passes (stop : Cut) : Bool → Nat → List Action → Bool
  | _, _, [] => true
  | ready, pc, a::rest =>
    !(ready && stop pc (.act a)) && passes stop true (pc+1) rest

-- Split the very same witnessed trace after an independently proved
-- straight-line prefix. The end cannot lie inside that prefix.
theorem First.split {ws stop ready e pc s w j u ops t}
    (h : First ws stop ready e pc s w j u)
    (code : matchesAt ws pc ops = true) (run : segment e pc s ops = some t)
    (outside : passes stop ready pc ops = true) :
    Edit.Runs ws e (pc + ops.length) t w j u := by
  induction ops generalizing pc s ready with
  | nil =>
    simp only [segment,Option.some.injEq] at run
    subst t
    exact h.run
  | cons a rest ih =>
    simp only [passes,Bool.and_eq_true,Bool.not_eq_true'] at outside
    simp only [matchesAt,Bool.and_eq_true,decide_eq_true_eq] at code
    rw [segment] at run
    cases ex : exec e pc s a with
    | none => rw [ex] at run; contradiction
    | some v =>
      rw [ex] at run
      cases h with
      | here f cut =>
        rw [code.1] at f
        cases f
        simp [cut] at outside
      | more f _ step tail =>
        rw [code.1] at f
        cases f
        simp only [Path.step,Path.ordinary,next,ex,Option.map_some,target] at step
        obtain ⟨rfl,rfl,rfl,_⟩ := step
        rw [List.length_cons,show pc+(rest.length+1) = pc+1+rest.length by omega]
        exact ih tail code.2 run outside.2

-- The initial instruction is ineligible, even on a self-edge.
def visit (ws : Words) (dest : Nat) (post : Test) :=
  seek ws (label dest) post (ws.length+1) false

theorem visited {ws dest post e pc s acc} (h : visit ws dest post e pc s acc = true) :
    ∃ t w, First ws (label dest) false e pc s w dest t ∧
      post (Edit.replay e w) dest t (acc++w) = true := by
  obtain ⟨k,t,w,r,done⟩ := sound h
  obtain ⟨_,_,ok⟩ := r.arrived
  have eq : k = dest := eq_of_beq ok
  subst k
  exact ⟨t,w,r,done⟩

end ArmBlock.Trace
