# Answer checks in Rust · fjell-contracts 0.1.0

Two representations can agree on counts while associating a record with a different owner. Compare the answers the product actually depends on.

## Check the fit

An isolated serialization round trip may need just a codec test. Add a contract when a second implementation answers the same business question.

Agreement on a selected set of facts only covers those facts. Add a separate question for each decision that could harm a user.

## Locate the implementation

Use Cargo.lock and cargo metadata to locate the selected crate source. Check the Git revision and active features, including transitive features. The expected entry in the distributed project is `AGENTS.md`. If an older artifact has no guide, compare the version and revision with the [reference checkout](https://github.com/fjellgrunn/rust-contracts/tree/29e077dc209815fc82cbfc419e72d031237885a2). Use the matching guide as an external reference.

Use a checked source revision and its lockfile. A version label alone does not establish registry availability.

## Start with the public surface

`facts`, `verify`, `audit`, `compare`

Normalize inputs through the declared profile. Keep typed errors from comparison and audit separate from a mismatching answer. Introduce an equal-total credit error to test the comparison.

Find the relevant definitions in [the source map](api.md). Inspect [the source example or test](https://github.com/fjellgrunn/rust-contracts/blob/29e077dc209815fc82cbfc419e72d031237885a2/tests/contracts.rs) for concrete argument shapes. Confirm imports with the package's own exports. Avoid paths inside an implementation just because an example can reach them from its source checkout.

## Ask for a bounded change

Extract facts from one approved fixture. Compare the identifiers and amounts returned by an independent query with the reference answers.

Keep application policy separate from what a library demonstrates. Amounts, membership and ownership agree for the same scope and observation time, including the zero identifier. Confirm the counterexample in [the verification guide](verify.md) before enabling the change.

## Give the agent a starting point

In a project-aware coding tool such as Claude Code, point to the exact installed directory. In ChatGPT, share the contract file, public declarations or cited test, and a small synthetic input. Omit customer data and credentials. Without a runner, ask for a test and label its result as predicted.

> Read the installed fjell-contracts manifest and FJELL_AGENT.json or the attached copies. State the revision and one reason to skip this dependency. Extract facts from one approved fixture. Compare the identifiers and amounts returned by an independent query with the reference answers. First propose a failing check. Deliberately join to the current owner rather than the owner at the event. Keep the grand total constant and demonstrate a failed comparison. Use only synthetic data. Ask before any external write or new service. Separate predictions from tests you actually ran. Return one matching answer, one counterexample with an equal total and the first differing fact.

[Read the machine contract](../FJELL_AGENT.json) · [Open the workflow](SKILL.md)
