# rowprism-rs

Skip irrelevant chunks in column scans.

Store up to 64 nullable integers per page. Maintain a validity bitmap and zone map, prune non-overlapping bounds, then combine a range mask with an optional selection bitmap. Iterate set bits to materialize only qualifying row offsets and a widened sum.

## Run the checks

Use Stable Rust with Cargo and rustfmt. From the repository root run the same checks as CI.

```sh
bash verify.sh
```

## Executable example

[Source](src/lib.rs) · [Full test suite](tests/engine.rs) · [Design decision](docs/design.md)

Compare masked range scans with a row-by-row filter across multiple pages. Exercise nulls, an incomplete page and sums above the signed 64-bit range. The following example is the full contents of `tests/engine.rs`.

```rust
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
```

## Limits

In-memory signed 64-bit data and inclusive ranges. A single bitmap word describes each page. Selection masks beyond the final row are ignored.

## Further work

Use SIMD kernels. See [contribution notes](CONTRIBUTING.md) and [license](LICENSE).
