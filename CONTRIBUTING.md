# Contributing

Run `bash verify.sh` before proposing changes. Include a minimal reproducer for each behavioral fix. Update [tests/engine.rs](tests/engine.rs) and describe the effect on memory use and running time.

In-memory signed 64-bit data and inclusive ranges. A single bitmap word describes each page. Selection masks beyond the final row are ignored.
