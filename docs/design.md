# Analytics

## Goal

Skip irrelevant chunks in column scans.

## Decision

Store up to 64 nullable integers per page. Maintain a validity bitmap and zone map, prune non-overlapping bounds, then combine a range mask with an optional selection bitmap. Iterate set bits to materialize only qualifying row offsets and a widened sum.

## Constraints

In-memory signed 64-bit data and inclusive ranges. A single bitmap word describes each page. Selection masks beyond the final row are ignored.

## Verification

Compare masked range scans with a row-by-row filter across multiple pages. Exercise nulls, an incomplete page and sums above the signed 64-bit range. Run [the checks](../tests/engine.rs) with `bash verify.sh`. The optional `bash benchmark.sh` measures the full verification cycle, including tool startup and compilation where applicable.
