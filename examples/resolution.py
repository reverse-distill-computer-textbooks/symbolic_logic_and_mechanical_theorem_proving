"""Tiny propositional resolution with replayable refutations.

Literal bits are adjacent pairs: p, not p, q, not q, and so on.
A clause is a disjunction of its set bits; 0 is the empty clause.
A CNF is a conjunction of clauses. Tautological clauses can be discarded.
"""
import sys


def proper(clause, n):
    return 0 <= clause < (1 << (2*n)) and all(
        (clause >> (2*i)) & 3 != 3 for i in range(n)
    )


def valid_input(cnf, n):
    return 0 <= n <= 15 and all(0 <= c < (1 << (2*n)) for c in cnf)


def refute(cnf, n):
    if not valid_input(cnf, n):
        raise ValueError('input outside the declared vocabulary')
    rows = []
    seen = set()
    for c in cnf:
        if proper(c, n) and c not in seen:
            rows.append((c, None))
            seen.add(c)
            if c == 0:
                return rows
    j = 0
    while j < len(rows):
        b = rows[j][0]
        for i in range(j):
            a = rows[i][0]
            for v in range(2*n):
                x, y = 1 << v, 1 << (v ^ 1)
                if a & x and b & y:
                    c = (a & ~x) | (b & ~y)
                    if proper(c, n) and c not in seen:
                        rows.append((c, (i, j, v)))
                        seen.add(c)
                        if c == 0:
                            return rows
        j += 1
    return None


def verify(cnf, n, proof):
    if not valid_input(cnf, n) or not proof or proof[-1][0] != 0:
        return False
    for k, (c, inference) in enumerate(proof):
        if not proper(c, n):
            return False
        if inference is None:
            if c not in cnf:
                return False
        else:
            i, j, v = inference
            if not (0 <= i < j < k and 0 <= v < 2*n):
                return False
            a, b = proof[i][0], proof[j][0]
            x, y = 1 << v, 1 << (v ^ 1)
            if not (a & x and b & y) or c != ((a ^ x) | (b ^ y)):
                return False
    return True


def satisfiable(cnf, n):
    return any(all(any(c & (1 << v) and ((assignment >> (v//2)) & 1) != v % 2
                       for v in range(2*n)) for c in cnf)
               for assignment in range(1 << n))


def require(ok):
    if not ok:
        raise AssertionError("resolution fixture failed")


def test():
    # All nine non-tautological clauses on two variables, including empty.
    universe = [c for c in range(16) if proper(c, 2)]
    for subset in range(1 << len(universe)):
        cnf = [c for i, c in enumerate(universe) if subset & (1 << i)]
        proof = refute(cnf, 2)
        require((proof is None) == satisfiable(cnf, 2))
        require(proof is None or verify(cnf, 2, proof))
    cnf = [1, 2]
    require(verify(cnf, 1, [(1, None), (2, None), (0, (0, 1, 0))]))
    for bad in ([], [(0, None)], [(1, None)],
                [(1, None), (2, None), (0, (0, 1, 1))],
                [(1, None), (2, None), (0, (0, 2, 0))],
                [(1, None), (2, None), (1, (0, 1, 0)), (0, (0, 1, 0))]):
        require(not verify(cnf, 1, bad))
    require(refute([3], 1) is None)
    print("512 CNFs checked against truth tables; 6 malformed proofs rejected")


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        test()
    else:
        # p, not p or q, not q: use resolution twice to derive empty.
        cnf = [1, 6, 8]
        proof = refute(cnf, 2)
        require(verify(cnf, 2, proof))
        print(f"empty clause derived; {len(proof)} certificate rows verified")
