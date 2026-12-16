# Appendix A. Reading a unit-resolution program

This appendix is a useful place to examine the handoff from mathematical inference to data structures. Use the historical listing to trace control and the example runs to learn what its output actually certifies. The exercise below uses an independent propositional example.

## A.1 The unit binary inference

At least one parent in unit binary resolution is a single literal. Resolve unit `P` with a clause containing `¬P`; the remainder is the child. First-order versions must rename parent variables apart and unify the complementary atoms, applying the substitution throughout the child. The restriction is an efficient way to propagate facts; it is not a complete general resolution procedure for arbitrary clause sets.

## A.2 Implementation decisions

Separate the agenda of newly derived units from lookup structures for clauses that could react to a unit. Indexing complementary predicate symbols avoids trying unrelated parents. Canonicalization reduces duplicates, but don't discard the information needed to replay a derivation. Define what an empty agenda means for the supported fragment; in general it only means this strategy cannot proceed.

## A.3 How to audit the listing

Find the representations for terms, clauses, substitutions, and proof steps before walking the main loop. Mark where a new clause receives an identifier. Then follow its parents through normalization and deletion. Check boundary inputs separately: initial empty clause, repeated literal, inconsistent units, and an agenda with no eligible units.

## A.4 How to check an example run

Reconstruct each child from its parents and pivot, rather than trusting a trace that merely ends in the empty clause. A compact checker can test clause membership, complementarity, and exact child reconstruction. For a first-order trace it must also verify the substitutions and variable separation reported by the proof.

## Worked example: three propagations

Label inputs 1: `T`, 2: `¬T ∨ C`, 3: `¬C ∨ S`, 4: `¬S`. Step 5 resolves 1 and 2 on `T`, yielding `C`. Step 6 resolves 5 and 3 on `C`, yielding `S`. Step 7 resolves 6 and 4 on `S`, yielding the empty clause. A certificate only needs these parent identifiers and pivots in addition to the input and the child records.

## Questions and answers

**Can no units mean unsatisfiable?** Yes. All four binary clauses over two variables, one for each choice of literal signs, exclude all four valuations. No unit step is available initially.

**Why not store only the final clause?** An isolated empty clause says what the solver claims. The parents and pivots say why the checker should believe it.

The companion lab is a fresh propositional illustration, not a port of the historic listing. See the [proof certificate lab](start.md#proof-certificate-lab).
