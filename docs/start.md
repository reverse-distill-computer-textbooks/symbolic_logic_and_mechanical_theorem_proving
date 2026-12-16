# Start here

When a tool tells you a property follows from a specification, what exactly should you trust? This guide follows the path from choosing a logic to checking a concrete piece of evidence: a derivation that ends in contradiction. The technical core is the separation between the **semantics** (which interpretations satisfy a sentence), the **rule** (which inference is sound), and the **search** (which inference to try next).

![Three stages: encode a goal as clauses, search for an empty clause, then replay the derivation](../assets/proof.svg)

## Suggested routes

- **New to logic:** Start with [Boolean models](02.md), then [first-order formulas](03.md) and [ground instances](04.md).
- **Implementing a prover:** Work through [resolution](05.md) and then compare [semantic restrictions](06.md), [linear search](07.md), and [first-order equality](08.md). Keep rule-checking separate from heuristics.
- **Verifying programs:** Read [program analysis](10.md) and [deductive answers](11.md) after the core. Pay particular attention to what you wrote down as an assumption and what the prover actually established.

## Proof certificate lab

Run the [Python implementation](../examples/resolution.py) or the [Rust implementation](../examples/resolution.rs). The three input clauses say that a paper request is logged, that logging implies review, and that review does not occur. Resolving those conditions produces the empty clause. A checker independently replays each cited inference. For satisfiable inputs, an assignment plays the opposite role: it witnesses that no refutation is possible.

The exercise deliberately uses a finite propositional vocabulary. Its exhaustive truth-table oracle is a regression test, not a practical approach to first-order proof search. See the [lab instructions](../labs/README.md) for literal encoding and test commands.

## Edition map

The [printed Academic Press contents](https://api.pageplace.de/preview/DT0400.9780080917283_A23591755/preview-9780080917283_A23591755.pdf#page=8) establish the order and numbered IDs. The [Elsevier edition record](https://shop.elsevier.com/books/symbolic-logic-and-mechanical-theorem-proving/chang/978-0-08-091728-3) describes the same first edition as an ebook; the 2014 digital release date is not a new edition. Section names in this companion are editorial. The printed TOC distinguishes A* in §§11.8–11.9 from A in §11.11; the web listing flattens this notation.
