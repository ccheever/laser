import S4Shape.V2.ScanMemory.Steps

-- @ref LLP 0002.003#118-s4-the-route — order actual continuations to identify arbitrary returned prefixes before replay.
namespace S4Shape.V2.ScanMemory.ControlOrder
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

/-- Loop markers retain their saved first rank. Expressions and state do not
enter the order: a successful loop test checks the new rank before resuming. -/
def weight : Stmt → Nat
  | .seq a b => weight a + weight b + 1
  | .ite prep _ yes no => weight prep + weight yes + weight no + 1
  | .while prep _ _ body => weight prep + weight body + 1
  | _ => 1

theorem weight_pos (s : Stmt) : 0 < weight s := by
  cases s <;> simp only [weight] <;> omega

def keyParts (size : Nat) (previous : Option (List Nat)) (phase : Nat) : List Nat :=
  match previous with
  | none => [size,1,0,phase]
  | some rank => [size,0,rank.headD 0,phase]

def key : Task → List Nat
  | .stmt (.while prep _ _ body) => keyParts (weight prep + weight body + 1) none 2
  | .stmt stmt => keyParts (weight stmt) none 0
  | .branch _ yes no => keyParts (weight yes + weight no + 1) none 0
  | .loopHead prep _ _ body previous => keyParts (weight prep + weight body + 1) previous 1
  | .loopTest prep _ _ body previous => keyParts (weight prep + weight body + 1) previous 0
  | .loopNext prep _ _ body rank => keyParts (weight prep + weight body + 1) (some rank) 2
  | .loopBreak _ => keyParts 0 none 0

def taskSize : Task → Nat
  | .stmt s => weight s
  | .branch _ yes no => weight yes + weight no + 1
  | .loopHead prep _ _ body _ | .loopTest prep _ _ body _ | .loopNext prep _ _ body _ =>
      weight prep + weight body + 1
  | .loopBreak _ => 0

abbrev KeyLT := List.Lex (α := Nat) (· < ·)
abbrev TodoLT := List.Lex KeyLT
abbrev StackLT := List.Lex TodoLT

def todo (tasks : List Task) : List (List Nat) := tasks.reverse.map key
def stack (c : Config) : List (List (List Nat)) :=
  c.callers.reverse.map (fun caller => todo caller.rest) ++ [todo c.todo]

theorem lex_prefix {α : Type} {r : α → α → Prop} (pre : List α) {xs ys : List α}
    (h : List.Lex r xs ys) : List.Lex r (pre ++ xs) (pre ++ ys) := by
  induction pre with
  | nil => exact h
  | cons a rest ih => exact .cons ih

theorem lex_prefix_shorter {α : Type} {r : α → α → Prop} (pre : List α) (x : α) (tail : List α) :
    List.Lex r pre (pre ++ x :: tail) := by
  simpa using lex_prefix pre (List.Lex.nil (a := x) (l := tail) (r := r))

theorem key_trans (h : KeyLT x y) (k : KeyLT y z) : KeyLT x z := List.lex_trans Nat.lt_trans h k
theorem todo_trans (h : TodoLT x y) (k : TodoLT y z) : TodoLT x z := List.lex_trans key_trans h k
theorem stack_trans (h : StackLT x y) (k : StackLT y z) : StackLT x z := List.lex_trans todo_trans h k
theorem key_irrefl (x) : ¬ KeyLT x x := List.lex_irrefl Nat.lt_irrefl x
theorem todo_irrefl (x) : ¬ TodoLT x x := List.lex_irrefl key_irrefl x
theorem stack_irrefl (x) : ¬ StackLT x x := List.lex_irrefl todo_irrefl x

theorem parts_size (less : a < b) : KeyLT (keyParts a ra pa) (keyParts b rb pb) := by
  cases ra <;> cases rb <;> exact .rel less

theorem parts_phase (less : a < b) : KeyLT (keyParts size rank a) (keyParts size rank b) := by
  cases rank <;> exact .cons (.cons (.cons (.rel less)))

theorem parts_first : KeyLT (keyParts size (some rank) phase) (keyParts size none phase') :=
  .cons (.rel (by decide))

theorem parts_rank (less : rank.headD 0 < old.headD 0) :
    KeyLT (keyParts size (some rank) phase) (keyParts size (some old) phase') :=
  .cons (.cons (.rel less))

theorem parts_head (size rank phase) : (keyParts size rank phase).headD 0 = size := by
  cases rank <;> rfl

theorem parts_ne_nil (size rank phase) : keyParts size rank phase ≠ [] := by
  cases rank <;> simp [keyParts]

theorem key_head (task : Task) : (key task).headD 0 = taskSize task := by
  cases task <;> simp only [key,taskSize]
  case stmt s => cases s <;> exact parts_head _ _ _
  all_goals exact parts_head _ _ _

theorem key_ne_nil (task : Task) : key task ≠ [] := by
  cases task <;> simp only [key]
  case stmt s => cases s <;> exact parts_ne_nil _ _ _
  all_goals exact parts_ne_nil _ _ _

theorem task_smaller (less : taskSize a < taskSize b) : KeyLT (key a) (key b) := by
  have bound : (key a).headD 0 < (key b).headD 0 := by simpa only [key_head] using less
  cases ka : key a with
  | nil => exact False.elim (key_ne_nil a ka)
  | cons x xs =>
    cases kb : key b with
    | nil => exact False.elim (key_ne_nil b kb)
    | cons y ys => exact .rel (by simpa only [ka,kb,List.headD_cons] using bound)

theorem todo_drop (task : Task) (rest : List Task) : TodoLT (todo rest) (todo (task :: rest)) := by
  simp only [todo,List.reverse_cons,List.map_append,List.map_cons,List.map_nil]
  exact lex_prefix_shorter _ _ _

theorem todo_replace (h : KeyLT (key next) (key task)) (rest : List Task) (front : List Task) :
    TodoLT (todo (front ++ next :: rest)) (todo (task :: rest)) := by
  simp only [todo,List.reverse_append,List.reverse_cons,List.map_append,List.map_cons,List.map_nil,
    List.append_assoc]
  exact lex_prefix _ (.rel h)

theorem stack_todo (c : Config) (h : TodoLT (todo tasks) (todo c.todo)) :
    StackLT (stack {c with todo := tasks}) (stack c) :=
  lex_prefix _ (.rel h)

theorem stack_same {c t : Config} (callers : t.callers = c.callers)
    (h : TodoLT (todo t.todo) (todo c.todo)) : StackLT (stack t) (stack c) := by
  simp only [stack,callers]
  exact lex_prefix _ (.rel h)

end S4Shape.V2.ScanMemory.ControlOrder
