# Appendix B. Checking the equality argument

The print contents gives this appendix no descriptive title. The [publisher’s chapter list](https://www.sciencedirect.com/book/9780080917283/symbolic-logic-and-mechanical-theorem-proving) places it on pages 306–308. A [description of the physical first edition](https://www.abebooks.com/first-edition/Symbolic-Logic-Mechanical-Theorem-Proving-Computer/22447190199/bd) identifies the body as a proof of Lemma 8.2. The bibliography begins separately on page 309. Read the source lemma in Chapter 8 alongside the proof; the following is an independent warm-up, not the historical proof.

## Where to look for the key obligation

In equality proofs, applications that look like simple replacement often depend on a specific structural property. Record the given equations, the term or literal in which replacement occurs, and the law justifying that replacement. If the proof introduces special models, list each restriction and check where the argument requires it. An argument for a specialized class of structures does not transfer to every interpretation without an explicit bridge.

## Worked example: replacement inside a catalogue record

Assume `a=b` and `Filed(label(a))`. In ordinary first-order logic with identity, the unary function `label` respects equality, so `label(a)=label(b)`. The predicate `Filed` cannot distinguish equal values, hence `Filed(label(b))`. Contrast a bare binary relation `Alias(a,b)`: a model with two distinct catalogue entries can make `Alias(a,b)` and `Filed(label(a))` true while `Filed(label(b))` is false. This is why the replacement step needs logical equality or explicit laws for the chosen relation.

## Questions and answers

**Is textual replacement always sound?** Not as a string operation. A proof must identify a term occurrence and handle variable scope and substitution correctly.

**How can I find a missing equality law?** Try constructing a tiny model that satisfies the stated premises but breaks one inference step. If the model is allowed by the intended semantics, identify the missing premise or revise the inference.
