use std::io::{self, Read};
use std::process::ExitCode;

fn rows(input: &str) -> impl Iterator<Item = (usize, Vec<&str>)> {
    input.lines().enumerate().filter_map(|(i, line)| {
        let line = line.trim();
        (!line.is_empty() && !line.starts_with('#'))
            .then(|| (i + 1, line.split_ascii_whitespace().collect()))
    })
}

use std::collections::{BTreeMap, BTreeSet};
fn run(input: &str, _args: &[String]) -> Result<String, String> {
    let mut root = None;
    let mut graph = BTreeMap::<&str, BTreeSet<&str>>::new();
    for (line, f) in rows(input) {
        match f.as_slice() {
            ["entry", name] if root.is_none() => root = Some(*name),
            ["edge", a, b] => {
                graph.entry(a).or_default().insert(b);
            }
            _ => return Err(format!("line {line}: invalid CFG record")),
        }
    }
    let mut seen = BTreeSet::new();
    let mut pending = vec![root.ok_or("missing entry")?];
    let (mut edges, mut sinks) = (0usize, 0);
    while let Some(node) = pending.pop() {
        if !seen.insert(node) {
            continue;
        }
        if let Some(next) = graph.get(node) {
            edges += next.len();
            pending.extend(next);
        } else {
            sinks += 1
        }
    }
    if sinks != 1 {
        return Err("expected one reachable sink".into());
    }
    let nodes = seen.len();
    Ok(format!(
        "nodes={nodes} edges={edges} cyclomatic={}\n",
        edges + 2 - nodes
    ))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut input = String::new();
    let result = io::stdin()
        .read_to_string(&mut input)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|_| run(&input, &args));
    match result {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(
            run(include_str!("../examples/input.txt"), &[]).unwrap(),
            "nodes=4 edges=4 cyclomatic=2\n"
        );
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("entry a\nedge a b\nedge a c", &[]).is_err());
    }
}
