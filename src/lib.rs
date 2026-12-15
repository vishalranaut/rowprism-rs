#[derive(Default)]
struct Page {
    data: Vec<i64>,
    valid: u64,
    limits: Option<(i64, i64)>,
}
#[derive(Default)]
pub struct Column(Vec<Page>);
#[derive(Debug, Default)]
pub struct Scan {
    pub rows: Vec<usize>,
    pub sum: i128,
    pub skipped: usize,
}
impl Column {
    pub fn push(&mut self, v: Option<i64>) {
        if self.0.last().is_none_or(|p| p.data.len() == 64) {
            self.0.push(Page::default())
        }
        let p = self.0.last_mut().unwrap();
        if let Some(x) = v {
            p.valid |= 1 << p.data.len();
            let (a, b) = p.limits.unwrap_or((x, x));
            p.limits = Some((a.min(x), b.max(x)))
        }
        p.data.push(v.unwrap_or_default())
    }
    pub fn scan(&self, lo: i64, hi: i64, filter: Option<&[u64]>) -> Result<Scan, &'static str> {
        if lo > hi || filter.is_some_and(|f| f.len() != self.0.len()) {
            return Err("invalid query");
        }
        let mut r = Scan::default();
        for (i, p) in self.0.iter().enumerate() {
            let mut mask = p.valid & filter.map_or(u64::MAX, |f| f[i]);
            if mask == 0 || p.limits.is_none_or(|(a, b)| a > hi || b < lo) {
                r.skipped += 1;
                continue;
            }
            let mut hits = 0u64;
            while mask != 0 {
                let k = mask.trailing_zeros() as usize;
                if (lo..=hi).contains(&p.data[k]) {
                    hits |= 1 << k
                }
                mask &= mask - 1
            }
            while hits != 0 {
                let k = hits.trailing_zeros() as usize;
                r.rows.push(i * 64 + k);
                r.sum += p.data[k] as i128;
                hits &= hits - 1
            }
        }
        Ok(r)
    }
}
