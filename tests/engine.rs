use rowprism_rs::*;
#[test]
fn row_oracle() {
    let mut c = Column::default();
    let data: Vec<_> = (0..257)
        .map(|i| if i % 5 == 0 { None } else { Some(i - 70) })
        .collect();
    for &x in &data {
        c.push(x)
    }
    for i in -80..200 {
        let r = c.scan(i, i + 15, Some(&[0x5555555555555555; 5])).unwrap();
        let want: Vec<_> = data
            .iter()
            .enumerate()
            .filter(|(j, v)| j % 2 == 0 && v.is_some_and(|x| x >= i && x <= i + 15))
            .map(|(j, _)| j)
            .collect();
        assert_eq!(r.rows, want);
        assert!(r.skipped >= 3)
    }
}
#[test]
fn extremes() {
    let mut c = Column::default();
    c.push(None);
    c.push(Some(i64::MAX));
    c.push(Some(i64::MAX));
    assert_eq!(c.scan(0, i64::MAX, None).unwrap().sum, 2 * i64::MAX as i128);
    assert!(c.scan(1, 0, None).is_err());
    assert!(c.scan(0, 1, Some(&[])).is_err())
}

#[test]
fn null_page_and_partial_tail() {
    let mut c = Column::default();
    for _ in 0..64 {
        c.push(None);
    }
    c.push(Some(-4));
    let mask = [u64::MAX; 2];
    let r = c.scan(-4, 0, Some(&mask)).unwrap();
    assert_eq!(r.rows, [64]);
    assert_eq!(r.sum, -4);
    assert_eq!(r.skipped, 1);
    assert!(c.scan(-4, 0, Some(&[0, !1])).unwrap().rows.is_empty());
}
