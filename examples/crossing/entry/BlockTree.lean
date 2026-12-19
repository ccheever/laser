-- @ref LLP 0049.017.011#moving-data-across-branches
import Region
import Route

namespace ArmBlock.Region
set_option maxHeartbeats 2000000
set_option maxRecDepth 4096

-- Resolve only control and ports. Computation, memory, and permissions
-- still come from Path.step. Port lookup and byte decoding are closed
-- computations, independent of the universally quantified entry state.
inductive Tree where
  | exit (j : Nat)
  | action (op : Op) (rest : Tree)
  | flag (c : Cond) (yes no : Tree)
  | zero (a : Nat) (yes no : Tree)
  deriving DecidableEq

def Tree.run (e : Env) (s : State) (post : Post) : Tree → Prop
  | .exit j => post j s []
  | .action op rest =>
    Path.step e 0 s (fun m _ t w => rest.run m t (fun j u v => post j u (w++v))) op
  | .flag c yes no =>
    if s.f.test c then yes.run e s post else no.run e s post
  | .zero a yes no =>
    if s.low a == 0 then yes.run e s post else no.run e s post

def tree (code : Path.Code) (port : MapPC) : Nat → Nat → Option Tree
  | 0, _ => none
  | n+1, i => do
    let go := fun j => match port j with
      | some p => some (Tree.exit p)
      | none => tree code port n j
    let op ← code[i]?.join
    match op with
    | .jump k => go k
    | .branch c k => return .flag c (← go k) (← go (i+1))
    | .zero a k => return .zero a (← go k) (← go (i+1))
    | .nonzero a k => return .zero a (← go (i+1)) (← go k)
    | op =>
      guard (Route.stable op)
      return .action op (← go (i+1))

variable {e : Env} {s : State} {i j n : Nat} {post : Post}
variable {code : Path.Code} {port : MapPC} {t : Tree} {timeout : Prop}

-- Stable data actions fall through and have no address-dependent
-- semantics. Keep their entire original action in the tree.
theorem stable {op} (ok : Route.stable op = true)
    (go : Env → Nat → State → Laser.Portable.Writes → Prop) :
    Path.step e i s go op = Path.step e 0 s (fun m _ => go m (i+1)) op := by
  unfold Path.step
  cases Path.change e s op with
  | some _ => rfl
  | none =>
    unfold Path.ordinary
    cases h : next e i s op with
    | none =>
      cases g : next e 0 s op with
      | none => rfl
      | some pair =>
        obtain ⟨p,u⟩ := pair
        have := (Route.fall ok g i).2.2
        rw [h] at this
        contradiction
    | some pair =>
      obtain ⟨p,u⟩ := pair
      obtain ⟨rfl,_,g⟩ := Route.fall ok h 0
      rw [g]

theorem runTree (ok : tree code port n i = some t) :
    path timeout code port n e i s post = t.run e s post := by
  induction n generalizing i t e s post with
  | zero => contradiction
  | succ n ih =>
    let go := fun j => match port j with
      | some p => some (Tree.exit p)
      | none => tree code port n j
    have after {j t} (h : go j = some t) (m : Env) (v : State) (p : Post) :
        resume port (fun k u => path timeout code port n m k u p) j v p = t.run m v p := by
      unfold go at h
      cases dest : port j <;> rw [dest] at h <;> simp only [resume,dest]
      · exact ih h
      · cases h; rfl
    rw [tree] at ok
    rw [path]
    cases f : code[i]?.join with
    | none => simp [f] at ok
    | some op =>
      rw [f] at ok
      have ordinary (h : Route.stable op = true)
          (form : ∃ tail, go (i+1) = some tail ∧ t = .action op tail) :
          Path.step e i s (fun m k v w =>
            let p : Post := fun j u a => post j u (w++a)
            resume port (fun k u => path timeout code port n m k u p) k v p) op =
          t.run e s post := by
        obtain ⟨tail,good,rfl⟩ := form
        rw [stable h,Tree.run]
        congr 1
        funext m _ v w
        exact after good _ _ _
      cases op
      case jump k =>
        have h : go k = some t := ok
        simpa only [Path.step,Path.change,Path.ordinary,next,List.nil_append] using after h e s post
      case branch c k =>
        simp only [Option.bind_eq_bind,Option.bind_some,Option.bind_eq_some_iff,
          Option.pure_def,Option.some.injEq] at ok
        obtain ⟨y,a,b,d,rfl⟩ := ok
        simp only [Path.step,Path.change,Path.ordinary,next,Tree.run,List.nil_append]
        split
        · exact after a e s post
        · exact after d e s post
      case zero a k =>
        simp only [Option.bind_eq_bind,Option.bind_some,Option.bind_eq_some_iff,
          Option.pure_def,Option.some.injEq] at ok
        obtain ⟨y,h,b,d,rfl⟩ := ok
        simp only [Path.step,Path.change,Path.ordinary,next,Tree.run,List.nil_append]
        split
        · exact after h e s post
        · exact after d e s post
      case nonzero a k =>
        simp only [Option.bind_eq_bind,Option.bind_some,Option.bind_eq_some_iff,
          Option.pure_def,Option.some.injEq] at ok
        obtain ⟨y,h,b,d,rfl⟩ := ok
        simp only [Path.step,Path.change,Path.ordinary,next,Tree.run,List.nil_append,beq_iff_eq]
        split
        · exact after h e s post
        · exact after d e s post
      all_goals
        simp only [Option.bind_eq_bind,Option.bind_some,Option.bind_eq_some_iff,
          Option.pure_def,Option.some.injEq,guard] at ok
        obtain ⟨_,guard,a,step,rfl⟩ := ok
        apply ordinary
        · split at guard <;> first | assumption | contradiction
        · exact ⟨a,step,rfl⟩


def smaller (a b : Option Tree) : Prop :=
  match a,b with
  | some x, some y => ∀ e s post, x.run e s post → y.run e s post
  | _,_ => False

def subgraph (l r : Words) (ps : Ports) (i j n : Nat) :=
  smaller (tree (Path.decodeAll l) (source ps) n i)
    (tree (Path.decodeAll r) (target ps) n j)

theorem reduce {l r : Words} {ps : Ports} (ok : subgraph l r ps i j n) :
    Refines l r ps i j n n := by
  unfold subgraph smaller at ok
  split at ok
  · rename_i x y left right
    intro e s post
    rw [walk,walk,runTree left,runTree right]
    exact ok e s post
  contradiction

end ArmBlock.Region
