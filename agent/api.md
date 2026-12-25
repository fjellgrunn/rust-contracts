# Source map · fjell-contracts 0.1.0

Check `fjell-contracts` in Cargo.lock. The default crate name in source is `fjell_contracts`. Check for a local dependency rename in Cargo.toml.

## Start here

- [`facts`](https://github.com/fjellgrunn/rust-contracts/blob/29e077dc209815fc82cbfc419e72d031237885a2/src/lib.rs#L180) · declaration
- [`verify`](https://github.com/fjellgrunn/rust-contracts/blob/29e077dc209815fc82cbfc419e72d031237885a2/src/lib.rs#L227) · declaration
- [`audit`](https://github.com/fjellgrunn/rust-contracts/blob/29e077dc209815fc82cbfc419e72d031237885a2/src/lib.rs#L259) · declaration
- [`compare`](https://github.com/fjellgrunn/rust-contracts/blob/29e077dc209815fc82cbfc419e72d031237885a2/src/lib.rs#L263) · declaration

Normalize inputs through the declared profile. Keep typed errors from comparison and audit separate from a mismatching answer. Introduce an equal-total credit error to test the comparison.

Use these anchors to inspect the declarations and the relevant examples in a single revision. A file path is a reference for reading source. It does not grant a supported deep import. Confirm argument and return types before editing the caller.

## Read a check before implementing

- [`transfer_and_historical_queries`](https://github.com/fjellgrunn/rust-contracts/blob/29e077dc209815fc82cbfc419e72d031237885a2/tests/contracts.rs#L8)
- [`equal_score_different_credit`](https://github.com/fjellgrunn/rust-contracts/blob/29e077dc209815fc82cbfc419e72d031237885a2/tests/contracts.rs#L32)
- [`empty_typed_and_multiset`](https://github.com/fjellgrunn/rust-contracts/blob/29e077dc209815fc82cbfc419e72d031237885a2/tests/contracts.rs#L53)
- [`overflows_and_paths`](https://github.com/fjellgrunn/rust-contracts/blob/29e077dc209815fc82cbfc419e72d031237885a2/tests/contracts.rs#L67)
- [`portable_order_and_integral_answers`](https://github.com/fjellgrunn/rust-contracts/blob/29e077dc209815fc82cbfc419e72d031237885a2/tests/contracts.rs#L89)

The [reference file](https://github.com/fjellgrunn/rust-contracts/blob/29e077dc209815fc82cbfc419e72d031237885a2/tests/contracts.rs) comes from `29e077dc209815fc82cbfc419e72d031237885a2`. Its SHA-256 is `b147b6e5975a673c95188cdb333cf56df23326ec0c6f82fda29cc225e824a29f`. Compare the complete file at that commit with the recorded bytes if there is a version discrepancy.

## Catch the wrong result

Deliberately join to the current owner rather than the owner at the event. Keep the grand total constant and demonstrate a failed comparison.

[Run the source checks](verify.md) · [Plan an integration](use.md)
