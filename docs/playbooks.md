# Fjell Contracts playbook · Rust

1. Freeze a small closed snapshot and independently review the expected facts.
2. Run `compare` on the full snapshots. Investigate every change even when the
   business answer is unchanged. Record planned changes separately.
3. Run `verify` on actual reader output. In the Cup example, substitute today's
   club for the historical registration. A successful read must still fail
   the score check. See the [SQLite test](https://github.com/fjellgrunn/python-contracts/blob/main/tests/test_contracts.py).
4. Swap the goals for appearances 0 and 1. Confirm the scorer check fails and
   the score check passes. Preserve the original fixtures. Add a separate
   fixture for each new business requirement.

## Verify in a clean checkout

```sh
cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings
cargo test --locked && cargo run --locked --example demo
```

Record the revision and versions used. Keep real customer records and connection
strings out of reports. When the expected behavior changes, add a small failing
fixture to [Conformance](https://github.com/fjellgrunn/conformance) and name the affected guarantee.
