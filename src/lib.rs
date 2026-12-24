//! Check data preservation separately from application-level answers.
use fjell_schema::{Domain, Invalid, identity, parent, snapshot};
use serde_json::{Value as V, json};
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Contract,
    Answer,
    Overflow,
    Schema(Invalid),
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Contract => "CONTRACT",
            Self::Answer => "ANSWER",
            Self::Overflow => "OVERFLOW",
            Self::Schema(e) => e.code,
        })
    }
}
impl std::error::Error for Error {}
impl From<Invalid> for Error {
    fn from(e: Invalid) -> Self {
        Self::Schema(e)
    }
}
pub type Result<T> = std::result::Result<T, Error>;
const MAX: i128 = 9_007_199_254_740_991;
fn require(ok: bool) -> Result<()> {
    if ok { Ok(()) } else { Err(Error::Contract) }
}
fn string(x: &V) -> Result<&str> {
    x.as_str().ok_or(Error::Contract)
}
fn int(x: &V) -> Option<i64> {
    let f = x.as_f64()?;
    (f.fract() == 0.0 && f.abs() <= MAX as f64).then_some(f as i64)
}
fn valid(x: &V, width: usize) -> bool {
    x.as_array().is_some_and(|a| {
        a.iter().all(|r| {
            r.as_array().is_some_and(|r| {
                r.len() == width
                    && r.iter().all(|x| {
                        x.is_null()
                            || x.is_boolean()
                            || int(x).is_some()
                            || x.as_str().is_some_and(|s| !s.contains('\0'))
                    })
            })
        })
    })
}
fn normalize(x: &V) -> V {
    match x {
        V::Array(a) => V::Array(a.iter().map(normalize).collect()),
        V::Object(o) => V::Object(o.iter().map(|(k, v)| (k.clone(), normalize(v))).collect()),
        _ => int(x).map(V::from).unwrap_or_else(|| x.clone()),
    }
}
struct Path<'a> {
    steps: Vec<&'a str>,
    terminal: &'a str,
}
struct Rule<'a> {
    name: &'a str,
    source: &'a str,
    op: &'a str,
    paths: Vec<Path<'a>>,
    value: Option<Path<'a>>,
    expected: &'a [V],
}
fn path<'a>(d: &Domain, kt: &str, raw: &'a V, amount: bool) -> Result<Path<'a>> {
    let mut steps = string(raw)?.split('.').collect::<Vec<_>>();
    let terminal = steps.pop().ok_or(Error::Contract)?;
    require(steps.len() <= 8)?;
    let mut spec = d.kind(kt)?;
    for s in &steps {
        let target = if *s == "^" {
            &spec["parents"][0]
        } else {
            &spec["refs"][s.strip_prefix('@').ok_or(Error::Contract)?]
        };
        spec = d.kind(string(target)?)?;
    }
    let f = &spec["fields"][terminal];
    require(if amount {
        f["type"] == "integer" && f["nullable"] != true
    } else {
        f.is_object() || matches!(terminal, "$id" | "$pk" | "$deleted")
    })?;
    Ok(Path { steps, terminal })
}
fn compile<'a>(d: &Domain, c: &'a V) -> Result<Vec<Rule<'a>>> {
    let def = d.as_value();
    require(
        c.as_object().is_some_and(|m| m.len() == 4)
            && c["format"] == "fjell.contract/1"
            && c["domain"] == def["name"]
            && int(&c["version"]) == int(&def["version"]),
    )?;
    let checks = c["checks"].as_array().ok_or(Error::Contract)?;
    require((1..=128).contains(&checks.len()))?;
    let mut seen = HashSet::new();
    checks
        .iter()
        .map(|x| {
            let name = string(&x["name"])?;
            let op = string(&x["op"])?;
            let source = string(&x["from"])?;
            require(
                (1..=64).contains(&name.len())
                    && name.as_bytes()[0].is_ascii_alphabetic()
                    && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                    && seen.insert(name)
                    && def["items"].get(source).is_some(),
            )?;
            require(
                matches!(op, "rows" | "count" | "sum")
                    && x.as_object()
                        .is_some_and(|m| m.len() == 5 + usize::from(op == "sum")),
            )?;
            let cols = x["columns"].as_array().ok_or(Error::Contract)?;
            require(
                cols.len() <= 32
                    && (op != "rows" || !cols.is_empty())
                    && cols.iter().map(V::as_str).collect::<HashSet<_>>().len() == cols.len(),
            )?;
            let paths = cols
                .iter()
                .map(|s| path(d, source, s, false))
                .collect::<Result<Vec<_>>>()?;
            let value = if op == "sum" {
                Some(path(d, source, &x["value"], true)?)
            } else {
                None
            };
            require(valid(
                &x["expected"],
                cols.len() + usize::from(op != "rows"),
            ))?;
            let expected = x["expected"].as_array().ok_or(Error::Contract)?;
            if op != "rows" {
                require(
                    expected
                        .iter()
                        .all(|r| int(&r[cols.len()]).is_some_and(|n| op != "count" || n >= 0)),
                )?;
            }
            Ok(Rule {
                name,
                source,
                op,
                paths,
                value,
                expected,
            })
        })
        .collect()
}
fn lookup<'a>(mut row: &'a V, p: &Path, index: &HashMap<String, &'a V>) -> Result<V> {
    for step in &p.steps {
        let token = if *step == "^" {
            identity(&parent(&row["key"])?.ok_or(Error::Contract)?)?
        } else {
            identity(&row["refs"][&step[1..]]["key"])?
        };
        row = index.get(&token).ok_or(Error::Contract)?;
    }
    Ok(match p.terminal {
        "$id" => json!(identity(&row["key"])?),
        "$pk" => normalize(&row["key"]["pk"]),
        "$deleted" => json!(!row["events"]["deleted"]["at"].is_null()),
        f => normalize(&row[f]),
    })
}
/// Compute each answer over the complete supplied snapshot, including tombstones.
pub fn facts(d: &Domain, raw: &V, contract: &V) -> Result<V> {
    let rules = compile(d, contract)?;
    let rows = snapshot(d, raw)?;
    let mut index = HashMap::new();
    for row in &rows {
        index.insert(identity(&row["key"])?, row);
    }
    let mut result = json!({});
    for c in rules {
        let mut out = vec![];
        let mut groups: BTreeMap<String, (Vec<V>, i128)> = BTreeMap::new();
        if c.paths.is_empty() {
            groups.insert("[]".into(), (vec![], 0));
        }
        for row in rows.iter().filter(|r| r["key"]["kt"] == c.source) {
            let tuple = c
                .paths
                .iter()
                .map(|p| lookup(row, p, &index))
                .collect::<Result<Vec<_>>>()?;
            if c.op == "rows" {
                out.push(V::Array(tuple));
            } else {
                let delta = if let Some(p) = &c.value {
                    int(&lookup(row, p, &index)?).ok_or(Error::Contract)?
                } else {
                    1
                };
                groups
                    .entry(json!(tuple).to_string())
                    .or_insert((tuple, 0))
                    .1 += i128::from(delta);
            }
        }
        for (mut tuple, n) in groups.into_values() {
            if n.abs() > MAX {
                return Err(Error::Overflow);
            }
            tuple.push(json!(n as i64));
            out.push(V::Array(tuple));
        }
        out.sort_by_cached_key(V::to_string);
        result[c.name] = V::Array(out);
    }
    Ok(result)
}
/// Accept answers from independent readers, including SQL or an API.
pub fn verify(d: &Domain, contract: &V, answers: &V) -> Result<V> {
    let rules = compile(d, contract)?;
    if answers.as_object().is_none_or(|a| a.len() != rules.len()) {
        return Err(Error::Answer);
    }
    let mut checks = vec![];
    let mut passed = true;
    for c in rules {
        let actual = &answers[c.name];
        if !valid(actual, c.paths.len() + usize::from(c.op != "rows")) {
            return Err(Error::Answer);
        }
        let mut counts = HashMap::new();
        for r in c.expected {
            *counts.entry(normalize(r).to_string()).or_insert(0usize) += 1;
        }
        let mut unexpected = 0usize;
        for r in actual.as_array().ok_or(Error::Answer)? {
            let count = counts.entry(normalize(r).to_string()).or_default();
            if *count == 0 {
                unexpected += 1;
            } else {
                *count -= 1;
            }
        }
        let missing = counts.values().sum::<usize>();
        let ok = missing == 0 && unexpected == 0;
        passed &= ok;
        checks.push(json!({"name":c.name,"ok":ok,"missing":missing,"unexpected":unexpected}));
    }
    Ok(json!({"ok":passed,"checks":checks}))
}
pub fn audit(d: &Domain, raw: &V, contract: &V) -> Result<V> {
    verify(d, contract, &facts(d, raw, contract)?)
}
/// A full snapshot comparison counts all changes, independently of selected facts.
pub fn compare(d: &Domain, before: &V, after: &V) -> Result<V> {
    let index = |v: &V| -> Result<HashMap<String, V>> {
        snapshot(d, v)?
            .into_iter()
            .map(|r| Ok((identity(&r["key"])?, normalize(&r))))
            .collect()
    };
    let a = index(before)?;
    let b = index(after)?;
    let mut changed = 0;
    let mut unchanged = 0;
    let mut removed = 0u64;
    for (k, v) in &a {
        match b.get(k) {
            Some(other) if other == v => unchanged += 1,
            Some(_) => changed += 1,
            None => removed += 1,
        }
    }
    let added = b.len() - changed - unchanged;
    Ok(json!({"ok":a==b,"added":added,"removed":removed,"changed":changed,"unchanged":unchanged}))
}
