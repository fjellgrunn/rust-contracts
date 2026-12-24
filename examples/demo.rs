use fjell_contracts::{audit, compare, facts};
use fjell_schema::domain;
use serde_json::{Value as V, json};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let load = |n: &str| -> Result<V, Box<dyn std::error::Error>> {
        Ok(serde_json::from_str(&std::fs::read_to_string(format!(
            "fixtures/{n}.json"
        ))?)?)
    };
    let d = domain(&load("cup")?)?;
    let rows = load("cup-transfer")?;
    let rules = load("cup-contract")?;
    println!(
        "{}",
        json!({"storage":compare(&d,&load("cup-items")?,&rows)?,"score":facts(&d,&rows,&rules)?["score"],"history":audit(&d,&rows,&rules)?})
    );
    Ok(())
}
