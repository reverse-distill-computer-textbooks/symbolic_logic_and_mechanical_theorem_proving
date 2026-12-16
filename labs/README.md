# Lab: Check a resolution certificate

This standalone lab illustrates propositional binary resolution. A positive and a negative occurrence use adjacent bits: for example `p = 1`, `not p = 2`, `q = 4`, `not q = 8`. Within a clause, set bits mean OR; across clauses, rows mean AND. Mask zero is a false clause, whereas an empty list of clauses is a true conjunction. An input containing both signs of a variable in one clause is tautological and can be ignored. Use only nonnegative masks fitting the declared vocabulary; the shared teaching implementation supports at most 15 variables by Rust’s `u32` shift width and is intended for small fixtures.

The search stores at most one copy of each non-tautological clause. For a derived clause it records two earlier parent indices and the bit position of the pivot in the first parent. After checking input membership and pivot polarity, the verifier clears those complementary bits and reconstructs the child. A valid refutation finishes with the empty clause. It is normal for search to log some clauses that the final proof does not use.

```sh
python3 examples/resolution.py
python3 examples/resolution.py --test
rustc --edition=2021 -D warnings examples/resolution.rs -o /tmp/resolution
/tmp/resolution
/tmp/resolution --test
rustc --edition=2021 -D warnings --test examples/resolution.rs -o /tmp/resolution-tests
/tmp/resolution-tests
```

Both test suites enumerate all 512 subsets of the nine non-tautological clauses on two variables, including the empty clause, and compare the result with assignment enumeration. Every produced refutation is replayed. Six malformed proofs exercise rejection, including fabricated input clauses, wrong pivots and invalid parent indices.

**Try it:** Replace the demo’s last clause, `not q`, by `q`. Predict what `refute` should return. Then find an assignment witnessing satisfiability. Try adding a duplicate clause and compare the search log. For any satisfying case this lab reports no refutation, not a certificate of satisfiability; the test oracle explicitly looks for an assignment.
