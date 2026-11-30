# Verus proofs

`fresh_index.rs` models the vertex-index allocation of `advancing_front` (points abstracted to their `index: i64`) and proves that every generated point gets an index distinct from all existing ones, for any number of generated points, with no arithmetic overflow (the overflow path corresponds to the `expect("vertex index overflow")` panic).

```sh
verus verus/fresh_index.rs
# verification results:: 6 verified, 0 errors
```
Checked with Verus 0.2026.10.26.
