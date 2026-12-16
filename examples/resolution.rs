//! Literal bits are p, not p, q, not q, ... . Mask 0 is the empty clause.
use std::collections::HashSet;

type Row = (u32, Option<(usize, usize, u32)>);

fn proper(c: u32, n: u32) -> bool {
    c < 1 << (2*n) && (0..n).all(|i| (c >> (2*i)) & 3 != 3)
}

fn valid_input(cnf: &[u32], n: u32) -> bool {
    n <= 15 && cnf.iter().all(|&c| c < 1 << (2*n))
}

fn refute(cnf: &[u32], n: u32) -> Option<Vec<Row>> {
    assert!(valid_input(cnf, n), "input outside the declared vocabulary");
    let mut rows: Vec<Row> = Vec::new();
    let mut seen = HashSet::new();
    for &c in cnf {
        if proper(c, n) && seen.insert(c) {
            rows.push((c, None));
            if c == 0 { return Some(rows); }
        }
    }
    let mut j = 0;
    while j < rows.len() {
        let b = rows[j].0;
        for i in 0..j {
            let a = rows[i].0;
            for v in 0..2*n {
                let (x, y) = (1 << v, 1 << (v ^ 1));
                if a & x != 0 && b & y != 0 {
                    let c = (a & !x) | (b & !y);
                    if proper(c, n) && seen.insert(c) {
                        rows.push((c, Some((i, j, v))));
                        if c == 0 { return Some(rows); }
                    }
                }
            }
        }
        j += 1;
    }
    None
}

fn verify(cnf: &[u32], n: u32, proof: &[Row]) -> bool {
    if !valid_input(cnf, n) || proof.last().map(|r| r.0) != Some(0) { return false; }
    for (k, &(c, step)) in proof.iter().enumerate() {
        if !proper(c, n) { return false; }
        match step {
            None if !cnf.contains(&c) => return false,
            None => (),
            Some((i, j, v)) => {
                if !(i < j && j < k && v < 2*n) { return false; }
                let (a, b) = (proof[i].0, proof[j].0);
                let (x, y) = (1 << v, 1 << (v ^ 1));
                if a & x == 0 || b & y == 0 || c != ((a ^ x) | (b ^ y)) {
                    return false;
                }
            }
        }
    }
    true
}

fn satisfiable(cnf: &[u32], n: u32) -> bool {
    (0..1 << n).any(|a| cnf.iter().all(|&c|
        (0..2*n).any(|v| c & (1 << v) != 0 && (a >> (v/2)) & 1 != v % 2)))
}

#[cfg_attr(test, test)]
fn check_fixtures() {
    let universe: Vec<_> = (0..16).filter(|&c| proper(c, 2)).collect();
    for mask in 0..1 << universe.len() {
        let cnf: Vec<_> = universe.iter().enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0).map(|(_, &c)| c).collect();
        let proof = refute(&cnf, 2);
        assert_eq!(proof.is_none(), satisfiable(&cnf, 2));
        if let Some(p) = proof { assert!(verify(&cnf, 2, &p)); }
    }
    let cnf = [1, 2];
    assert!(verify(&cnf, 1, &[(1, None), (2, None), (0, Some((0, 1, 0)))]));
    for bad in [vec![], vec![(0, None)], vec![(1, None)],
                vec![(1, None), (2, None), (0, Some((0, 1, 1)))],
                vec![(1, None), (2, None), (0, Some((0, 2, 0)))],
                vec![(1, None), (2, None), (1, Some((0, 1, 0))), (0, Some((0, 1, 0)))]] {
        assert!(!verify(&cnf, 1, &bad));
    }
    assert!(refute(&[3], 1).is_none());
    println!("512 CNFs checked against truth tables; 6 malformed proofs rejected");
}

fn main() {
    if std::env::args().skip(1).eq(["--test"]) {
        check_fixtures();
    } else {
        // p, not p or q, not q: two resolution steps suffice.
        let cnf = [1, 6, 8];
        let proof = refute(&cnf, 2).expect("expected a refutation");
        assert!(verify(&cnf, 2, &proof));
        println!("empty clause derived; {} certificate rows verified", proof.len());
    }
}
