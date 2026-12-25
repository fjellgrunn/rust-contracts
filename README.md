[![Fjell Contracts · Rust. Check the answers an API returns.](https://raw.githubusercontent.com/fjellgrunn/.github/852d51c72c2be6148576036a765d66b113c54f45/art/rust-contracts.jpg)](https://getfjell.com/contracts.html?language=rust)

[Field guide](https://getfjell.com/contracts.html?language=rust) · [Diagram](https://getfjell.com/diagrams.html?language=rust#flow-contracts) · [Connections](https://getfjell.com/architecture.html?language=rust#part-contracts) · [Playbook](https://github.com/fjellgrunn/rust-contracts/blob/29e077dc209815fc82cbfc419e72d031237885a2/docs/playbooks.md) · [For agents](https://getfjell.com/agents.html)

# Fjell Contracts · Rust

> Protect an application answer during a migration. Keep the number of rows fixed, change a join and check whether the winning team changes.

A transfer can preserve every record and still change the answer to “Who won?”.
Test the business answers independently of a full snapshot comparison. Each
implementation evaluates the same declarations and can check answers obtained
from a different system, including SQL and a live application query.

**Source release 0.1.0** · [Specification](https://github.com/fjellgrunn/specification) · [Conformance](https://github.com/fjellgrunn/conformance) · [Playbook](docs/playbooks.md) · [Agent guide](AGENTS.md) · [TypeScript](https://github.com/fjellgrunn/contracts) · [Python](https://github.com/fjellgrunn/python-contracts)

## Run locally

Rust 1.89+ with Cargo and a system linker. Git is required for pinned source dependencies. Run at the repository root.

```sh
cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings
cargo test --locked && cargo run --locked --example demo
```

```rust
use fjell_contracts::{audit, compare, verify};
let storage = compare(&d, &source, &restored)?;
let computed = audit(&d, &restored, &contract)?;
let actual = verify(&d, &contract, &answers_from_api)?;
```
See [the working example](examples/demo.rs).

## Read the fixtures

[Cup](fixtures/cup-contract.json) reads appearances through their original
registration to credit the correct team and player. Compare the [27 starting
Items](fixtures/cup-items.json) to [28 after Mina moves](fixtures/cup-transfer.json).
One registration is closed and one added. The three historical answers remain
unchanged. Reassign the first goal to Jon. The score still passes, but the
scorers check finds two missing tuples and two unexpected tuples.

[Ledger](fixtures/ledger-contract.json) verifies the account balance in minor
units grouped by account and currency, the individual postings and the count.
Read [the domain](fixtures/ledger.json) alongside the contract.

## Contract version 1

A contract pins `format: "fjell.contract/1"`, application `domain` and `version`.
It contains 1–128 uniquely named checks. Each check has `from` (source kind),
`name`, `op`, `columns` and `expected`. A sum also has `value`. Each path
follows at most eight edges. Use `^` for the immediate parent, `@label` for a
named reference, then a field or `$pk`, `$id` (complete identity token) or
`$deleted`. Separate steps with periods. All source rows, including tombstones,
participate. Bound and authorize the complete input before calling.

| Operation | Columns (≤ 32) | Answer tuples |
| --- | --- | --- |
| `rows` | One or more distinct paths | Selected values with duplicates retained |
| `count` | Grouping paths | Group values then count |
| `sum` | Grouping paths | Group values then sum of a non-null integer path |

Ungrouped counts and sums return zero on empty input. Grouped aggregates on
empty input return no groups. Totals outside the safe integer range fail.
`facts` returns named row arrays sorted by compact JSON UTF-8 bytes for
display. `verify` compares typed multisets, independent of order. `audit`
evaluates and verifies together. `compare` counts full snapshots by typed
key and content. A success in one does not imply a success in the other.
Reports contain names and counts only. Treat raw facts as sensitive.

These are explicit application acceptance criteria. Review expected tuples
independently. Deriving both sides from the same potentially incorrect reader
can conceal an error.



The synthetic Cup and Ledger records are adapted from [example-team](https://github.com/fjellgrunn/example-team/tree/785acd728d555d5a5e91841f5bb22b3ba64e72cc/fixtures) under Apache-2.0.
