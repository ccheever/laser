import LaserCheck.EditOutcome

-- @ref LLP 0049.014.002#revision — check a successor against the decoded
-- program. Cut numbers are suggestions. Every step uses the fetched PC.
namespace Laser.Edit.Arm

def image (p : Problem) : Code :=
  ⟨(decode p.words).getD [], p.edit, p.out⟩

def cuts (c : Code) : List Nat :=
  0 :: c.ops.zipIdx.filterMap fun (op,i) => match op with
    | .zero .. | .ne .. => some (i+1)
    | _ => none

def Code.pc (c : Code) (k : Nat) := ((cuts c)[k]?).getD c.ops.length
def Code.span (c : Code) (k : Nat) := c.pc (k+1) - c.pc k

def argument (p : Problem) (source : Source) : Nat :=
  ((p.entry.find? fun (_,b) => decide (b = source)).map Prod.fst).getD 32

-- Suggest two roles from the entry clears and the writes of a loop.
-- The application must still prove the values at entry and every back
-- edge. A missing or ambiguous role can only make that proof harder.
def cleared (p : Problem) (k : Nat) : Nat × Option Nat :=
  let c := image p
  let regs := (c.ops.take (c.pc 1)).filterMap fun op => match op with
    | .clear d => some d
    | _ => none
  let ws := (p.words.drop (c.pc k)).take (c.span k)
  let writes := ws.foldl (fun m w => m ||| Laser.RegionCredits.vectorWrites w) 0
  ((regs.find? (fun r => writes.testBit r)).getD 32, regs.find? (fun r => !writes.testBit r))

-- A positive postcondition needs a successful step, including permissions.
-- The last step can branch. A return is proved separately with run.
def check (c : Code) (v : Views) (post : Nat → State → Prop) :
    Nat → Nat → State → Prop
  | 0, p, s => post p s
  | n+1, p, s =>
    match c.ops[p]? with
    | none => False
    | some op => match step c.edit v p s op with
      | none => False
      | some (q,t) => (n = 0 ∨ q = p+1) ∧ check c v post n q t

theorem follows {c v post n p s} (h : check c v post n p s) :
    ∃ q t, post q t ∧ ∀ fuel, run c v (fuel+n) p s = run c v fuel q t := by
  induction n generalizing p s with
  | zero => exact ⟨p,s,h,fun _ => rfl⟩
  | succ n ih =>
    rw [check] at h
    cases found : c.ops[p]? with
    | none => simp [found] at h
    | some op =>
      cases next : step c.edit v p s op with
      | none => simp [found,next] at h
      | some pair =>
        obtain ⟨q,t⟩ := pair
        simp only [found,next] at h
        obtain ⟨r,u,ok,cont⟩ := ih h.2
        refine ⟨r,u,ok,fun fuel => ?_⟩
        rw [Nat.add_succ,run,found,← cont]
        cases op <;> first | contradiction | simp only [Option.bind_eq_bind,Option.bind_some,next]

theorem block {c v n p q s} {post : State → Prop}
    (h : check c v (fun r t => r = q ∧ post t) n p s) :
    ∃ t, post t ∧ ∀ fuel, run c v (fuel+n) p s = run c v fuel q t := by
  obtain ⟨_,t,⟨rfl,ok⟩,run⟩ := follows h
  exact ⟨t,ok,run⟩
-- The outcome model omits preserved registers. Keep them outside
-- the decoded domain, even for constants that never reach the output.
#guard (decodeAt 0 0xd2800033).isNone  -- mov x19, #1
#guard (decodeAt 0 0x4f00e408).isNone  -- movi v8.16b, #0
#guard (decodeAt 0 0x4f00e41f).isSome  -- movi v31.16b, #0
end Laser.Edit.Arm
