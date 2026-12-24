use fjell_contracts::{Error, audit, compare, facts, verify};
use fjell_schema::domain;
use serde_json::{Value as V, json};
fn read(n: &str) -> V {
    serde_json::from_str(&std::fs::read_to_string(format!("fixtures/{n}.json")).unwrap()).unwrap()
}
#[test]
fn transfer_and_historical_queries() {
    let d = domain(&read("cup")).unwrap();
    let (old, rows, rules) = (
        read("cup-items"),
        read("cup-transfer"),
        read("cup-contract"),
    );
    let mut answers = facts(&d, &rows, &rules).unwrap();
    assert_eq!(facts(&d, &old, &rules).unwrap(), answers);
    assert_eq!(audit(&d, &rows, &rules).unwrap()["ok"], true);
    assert_eq!(
        compare(&d, &old, &rows).unwrap(),
        json!({"ok":false,"added":1,"removed":0,"changed":1,"unchanged":26})
    );
    assert_eq!(compare(&d, &rows, &old).unwrap()["removed"], 1);
    answers["score"] = json!([["m42", "harbor", 1], ["m42", "summit", 2]]);
    let report = verify(&d, &rules, &answers).unwrap();
    assert_eq!(
        report["checks"][0],
        json!({"name":"score","ok":false,"unexpected":2,"missing":2})
    );
    assert!(!report.to_string().contains("Mina"));
}
#[test]
fn equal_score_different_credit() {
    let d = domain(&read("cup")).unwrap();
    let mut rows = read("cup-transfer");
    for r in rows
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .filter(|r| r["key"]["kt"] == "appearance")
        .take(2)
    {
        r["goals"] = json!(1 - r["goals"].as_i64().unwrap());
    }
    let r = audit(&d, &rows, &read("cup-contract")).unwrap();
    assert_eq!(r["checks"][0]["ok"], true);
    assert_eq!(r["checks"][1]["ok"], false);
    assert_eq!(
        compare(&d, &read("cup-transfer"), &rows).unwrap()["changed"],
        2
    );
}
#[test]
fn empty_typed_and_multiset() {
    let d = domain(&read("ledger")).unwrap();
    let (rows, c) = (read("ledger-items"), read("ledger-contract"));
    assert_eq!(facts(&d, &json!([]), &c).unwrap()["entries"], json!([[0]]));
    let mut a = facts(&d, &rows, &c).unwrap();
    a["postings"].as_array_mut().unwrap().reverse();
    assert_eq!(verify(&d, &c, &a).unwrap()["ok"], true);
    a["postings"][1][0] = json!("0");
    assert_eq!(verify(&d, &c, &a).unwrap()["ok"], false);
    a["postings"][1] = a["postings"][0].clone();
    assert_eq!(verify(&d, &c, &a).unwrap()["checks"][1]["unexpected"], 1);
    assert_eq!(verify(&d, &c, &json!({})), Err(Error::Answer));
}
#[test]
fn overflows_and_paths() {
    let d = domain(&read("ledger")).unwrap();
    let mut rows = read("ledger-items");
    let mut c = read("ledger-contract");
    c["checks"][1]["columns"] = json!(["$deleted", "$id", "$pk", "currency"]);
    assert_eq!(facts(&d, &rows, &c).unwrap()["postings"][0][0], false);
    rows[2]["amountMinor"] = json!(9007199254740991i64);
    rows[3]["amountMinor"] = json!(1);
    assert_eq!(facts(&d, &rows, &c), Err(Error::Overflow));
    for p in [
        "^.^.^.$id",
        "currency",
        "@lost.name",
        "@merchant.name",
        "unknown",
    ] {
        c["checks"][0]["value"] = json!(p);
        assert_eq!(facts(&d, &json!([]), &c), Err(Error::Contract));
    }
}

#[test]
fn portable_order_and_integral_answers() {
    let d = domain(&read("ledger")).unwrap();
    let mut rows = read("ledger-items");
    let contract = read("ledger-contract");
    rows[2]["key"]["pk"] = json!(-0.0);
    rows[2]["amountMinor"] = json!(-1250.0);
    let got = facts(&d, &rows, &contract).unwrap();
    assert_eq!(got["postings"][0][0], json!(0));
    assert_eq!(got["postings"][0][3], json!(-1250));
    assert_eq!(verify(&d, &contract, &got).unwrap()["ok"], true);
    assert_eq!(
        compare(&d, &rows, &read("ledger-items")).unwrap()["ok"],
        true
    );
    for row in rows.as_array_mut().unwrap() {
        if row["key"]["kt"] == "entry" {
            row["category"] = if row["key"]["pk"].as_f64() == Some(0.) {
                json!("🚲")
            } else {
                json!("\u{e000}")
            };
        }
    }
    let order = json!([["\u{e000}", -2300], ["🚲", -1250]]);
    let rule = json!({"domain":"Ledger","format":"fjell.contract/1","version":1,"checks":[{"name":"groups","op":"sum","from":"entry","columns":["category"],"value":"amountMinor","expected":order}]});
    assert_eq!(facts(&d, &rows, &rule).unwrap()["groups"], order);
    rows.as_array_mut().unwrap().reverse();
    assert_eq!(facts(&d, &rows, &rule).unwrap()["groups"], order);
}
