use rowprism_rs::*;
#[test]
fn selection_matches_exact_reference() {
    let mut rng = 17u64;
    let mut next = || {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        rng
    };
    let mut column = Column::default();
    let original: Vec<_> = (0..4097)
        .map(|_| {
            if next() % 11 == 0 {
                None
            } else {
                Some(next() as i64)
            }
        })
        .collect();
    for &x in &original {
        column.push(x);
    }
    for _ in 0..1000 {
        let mask: Vec<_> = (0..65).map(|_| next()).collect();
        let a = next() as i64;
        let b = next() as i64;
        let (lo, hi) = (a.min(b), a.max(b));
        let result = column.scan(lo, hi, Some(&mask)).unwrap();
        let rows: Vec<_> = original
            .iter()
            .enumerate()
            .filter(|(i, x)| {
                mask[i / 64] & (1 << (i % 64)) != 0 && x.is_some_and(|v| lo <= v && v <= hi)
            })
            .map(|(i, _)| i)
            .collect();
        assert_eq!(result.rows, rows);
        assert_eq!(
            result.sum,
            rows.iter()
                .map(|&i| original[i].unwrap() as i128)
                .sum::<i128>()
        );
    }
}
