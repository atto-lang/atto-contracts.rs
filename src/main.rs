mod input;
use std::{collections::BTreeMap, env, process::ExitCode};

#[derive(Clone, Copy)]
struct Interval {
    min: i64,
    max: i64,
}

impl Interval {
    fn contains(self, other: Self) -> bool {
        self.min <= other.min && self.max >= other.max
    }
}

type Contracts<'a> = BTreeMap<&'a str, (Interval, Interval)>;

fn parse(input: &str) -> Result<Contracts<'_>, String> {
    let mut result = BTreeMap::new();
    for (line, record) in input.lines().enumerate() {
        let record = record.trim();
        if record.is_empty() || record.starts_with('#') {
            continue;
        }
        let fields: Vec<_> = record.split_ascii_whitespace().collect();
        let [name, in_min, in_max, out_min, out_max] = fields.as_slice() else {
            return Err(format!(
                "line {}: expected NAME IN_MIN IN_MAX OUT_MIN OUT_MAX",
                line + 1
            ));
        };
        let interval = |min: &str, max: &str| {
            let min = min.parse::<i64>().map_err(|_| "invalid lower bound")?;
            let max = max.parse::<i64>().map_err(|_| "invalid upper bound")?;
            if min > max {
                return Err("inverted interval");
            }
            Ok(Interval { min, max })
        };
        let bounds = (interval(in_min, in_max), interval(out_min, out_max));
        let (input, output) = match bounds {
            (Ok(input), Ok(output)) => (input, output),
            (Err(e), _) | (_, Err(e)) => return Err(format!("line {}: {e}", line + 1)),
        };
        if result.insert(*name, (input, output)).is_some() {
            return Err(format!("line {}: duplicate contract {name}", line + 1));
        }
    }
    Ok(result)
}

fn incompatible(old: Contracts<'_>, new: Contracts<'_>) -> Vec<String> {
    let mut findings = Vec::new();
    for (name, (old_input, old_output)) in old {
        match new.get(name) {
            None => findings.push(format!("{name}: removed")),
            Some((new_input, new_output)) => {
                if !new_input.contains(old_input) {
                    findings.push(format!("{name}: input interval narrowed"));
                }
                if !old_output.contains(*new_output) {
                    findings.push(format!("{name}: output interval widened"));
                }
            }
        }
    }
    findings
}

fn run() -> Result<bool, String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [old, new] = args.as_slice() else {
        return Err("usage: atto-contracts BASELINE CANDIDATE".into());
    };
    let read = |path: &std::ffi::OsString| {
        input::text(
            input::open_file(path).map_err(|e| e.to_string())?,
            1024 * 1024,
        )
        .map_err(|e| format!("{}: {e}", path.to_string_lossy()))
    };
    let before = read(old)?;
    let after = read(new)?;
    let changes = incompatible(
        parse(&before).map_err(|e| format!("baseline: {e}"))?,
        parse(&after).map_err(|e| format!("candidate: {e}"))?,
    );
    for change in &changes {
        println!("{change}");
    }
    if changes.is_empty() {
        println!("contracts compatible");
    }
    Ok(changes.is_empty())
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_contract_can_accept_more_and_promise_more() {
        let old = parse("resize 1 10 0 10").unwrap();
        let new = parse("resize 0 15 1 9").unwrap();
        assert!(incompatible(old, new).is_empty());
    }

    #[test]
    fn detects_breaking_pre_and_postconditions() {
        let old = parse("resize 1 10 0 10").unwrap();
        let new = parse("resize 2 10 0 11").unwrap();
        assert_eq!(
            incompatible(old, new),
            [
                "resize: input interval narrowed",
                "resize: output interval widened"
            ]
        );
        assert!(parse("resize 5 2 0 10").is_err());
    }
}

#[cfg(test)]
mod exhaustive_contract_tests {
    use super::*;

    #[test]
    fn interval_substitutability_matches_set_inclusion() {
        let intervals: Vec<_> = (-2_i64..=2)
            .flat_map(|min| (min..=2).map(move |max| Interval { min, max }))
            .collect();
        let subset =
            |a: Interval, b: Interval| (a.min..=a.max).all(|x| (b.min..=b.max).contains(&x));
        for &oi in &intervals {
            for &ni in &intervals {
                for &oo in &intervals {
                    for &no in &intervals {
                        let old = BTreeMap::from([("api", (oi, oo))]);
                        let new = BTreeMap::from([("api", (ni, no))]);
                        assert_eq!(
                            incompatible(old, new).is_empty(),
                            subset(oi, ni) && subset(no, oo)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn removed_api_is_incompatible_at_signed_extrema() {
        let old = parse("api -9223372036854775808 9223372036854775807 0 0").unwrap();
        assert_eq!(incompatible(old, BTreeMap::new()), ["api: removed"]);
    }
}

#[cfg(test)]
mod signed_boundary_tests {
    use super::*;

    #[test]
    fn extreme_endpoints_use_signed_order_without_overflow() {
        let full = Interval {
            min: i64::MIN,
            max: i64::MAX,
        };
        let low = Interval {
            min: i64::MIN,
            max: i64::MIN,
        };
        let high = Interval {
            min: i64::MAX,
            max: i64::MAX,
        };
        let negative = Interval { min: -1, max: -1 };
        let zero = Interval { min: 0, max: 0 };
        let intervals = [full, low, high, negative, zero];
        for (i, &outer) in intervals.iter().enumerate() {
            for (j, &inner) in intervals.iter().enumerate() {
                assert_eq!(outer.contains(inner), i == 0 || i == j);
            }
        }
        let old = BTreeMap::from([("api", (low, full))]);
        let new = BTreeMap::from([("api", (full, high))]);
        assert!(incompatible(old.clone(), new.clone()).is_empty());
        assert_eq!(
            incompatible(new, old),
            [
                "api: input interval narrowed",
                "api: output interval widened"
            ]
        );
    }
}
