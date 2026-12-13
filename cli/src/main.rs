mod input;
use std::io;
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
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().map_err(|_| "arguments must be UTF-8"))
        .collect::<Result<Vec<_>, _>>();
    let args = match args {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    if !args.is_empty() {
        eprintln!("unexpected arguments");
        return ExitCode::from(2);
    }
    let result = input::text(io::stdin().lock(), 1024 * 1024)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|input| run(&input, &args));
    match result {
        Ok(output) => {
            use std::io::Write;
            match std::io::stdout().lock().write_all(output.as_bytes()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("stdout: {error}");
                    ExitCode::from(2)
                }
            }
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
            run(include_str!("../../examples/input.txt"), &[]).unwrap(),
            "nodes=4 edges=4 cyclomatic=2\n"
        );
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("entry a\nedge a b\nedge a c", &[]).is_err());
    }
}
