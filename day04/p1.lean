inductive Color where
  | red | orange | yellow | green | blue | violet
  deriving Repr, BEq, DecidableEq

def charToColor? : Char → Option Color
  | 'r' => some Color.red
  | 'o' => some Color.orange
  | 'y' => some Color.yellow
  | 'g' => some Color.green
  | 'b' => some Color.blue
  | 'v' => some Color.violet
  | _   => none

def length {α : Type} (xs : List α) : Nat :=
  match xs with
  | [] => 0
  | _ :: ys => Nat.succ (length ys)

def sliceConsistent : List (Option Color) → Option Color → Bool
  | [], _ => true
  | none :: xs, expected => sliceConsistent xs expected
  | some c :: xs, none => sliceConsistent xs (some c)
  | some c :: xs, some e => (c == e) && sliceConsistent xs (some e)

def takeEvery (p : Nat) (xs : List (Option Color)) : List (Option Color) :=
  match xs with
  | [] => []
  | x :: rest => x :: takeEvery p (rest.drop (p - 1))
termination_by xs.length
decreasing_by
  simp_wf
  cases p <;> simp_all [Nat.lt_succ_of_le]

def isPeriodValid (barcode : List (Option Color)) (p : Nat) : Bool :=
  (List.range p).all fun offset =>
    sliceConsistent (takeEvery p (barcode.drop offset)) none

def minInstructions (line : String) : Nat :=
  let barcode := (line.replace "\r" "").toList.map charToColor?
  let n := length barcode
  if n == 0 then 0
  else
    let candidates := (List.range n).map (· + 1)
    match candidates.find? (isPeriodValid barcode) with
    | some p => p
    | none   => n

def sum (xs : List Nat) : Nat :=
  xs.foldl (fun acc x => acc + x) 0

def main : IO Unit := do
  let stdin ← IO.getStdin
  let rawInput ← stdin.readToEnd
  let lines := rawInput.splitOn "\n"
  let counts := lines.map minInstructions
  IO.println s!"Aloha, Elves! Total instructions should be: {sum counts}"

#eval
  let sample := "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???"
  sum ((sample.splitOn "\n").map minInstructions)

-- Prints the answer for the real puzzle input (run from the day04 directory)
#eval do
  let input ← IO.FS.readFile "input.txt"
  let counts := (input.splitOn "\n").map minInstructions
  IO.println s!"p1 answer: {sum counts}"
