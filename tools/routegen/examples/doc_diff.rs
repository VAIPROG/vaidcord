//! Compare saved Discord reference Markdown with both the schema and shared SDK routes.
use std::{collections::BTreeSet, env, fs, io};

fn key(verb: &str, path: &str) -> String {
    let mut result = format!("{verb} ");
    let mut variable = false;
    let mut link = false;
    for ch in path.chars() {
        match ch {
            ')' if link => link = false,
            _ if link => (),
            '(' if !variable => link = true,
            '{' => {
                variable = true;
                result.push_str("{}");
            }
            '}' => variable = false,
            '[' | ']' => (),
            _ if !variable => result.push(ch),
            _ => (),
        }
    }
    result
}

fn routes(text: &str) -> BTreeSet<String> {
    let mut result = BTreeSet::new();
    let mut lines = text.lines().map(str::trim).peekable();
    let mut fenced = false;
    while let Some(line) = lines.next() {
        if line.starts_with("```") {
            fenced = !fenced;
        }
        if fenced {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(verb @ ("GET" | "PUT" | "POST" | "PATCH" | "DELETE")) = parts.next() else {
            continue;
        };
        let path = parts
            .next()
            .or_else(|| lines.peek().copied())
            .unwrap_or_default();
        if path.starts_with('/') {
            result.insert(key(verb, path));
        }
    }
    result
}

fn main() -> io::Result<()> {
    let dir = env::args_os()
        .nth(1)
        .expect("usage: doc_diff <markdown-directory>");
    let snapshot = routes(include_str!("../../discord-v10.txt"));
    let shared: BTreeSet<_> = include_str!("../../routes.txt")
        .lines()
        .map(|row| {
            let mut parts = row.split_whitespace().skip(1);
            key(parts.next().unwrap(), parts.next().unwrap())
        })
        .collect();
    let mut docs = BTreeSet::new();
    for file in fs::read_dir(dir)? {
        let path = file?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            docs.extend(routes(&fs::read_to_string(path)?));
        }
    }
    if docs.is_empty() {
        return Err(io::Error::other("No REST routes recognized in Markdown"));
    }
    println!(
        "{} documented operations. Outside the snapshot:",
        docs.len()
    );
    for op in docs.difference(&snapshot) {
        let label = if shared.contains(op) {
            "shared"
        } else {
            "review"
        };
        println!("[{label}] {op}");
    }
    Ok(())
}

#[test]
fn linked_and_plain_parameters_match_and_examples_are_skipped() {
    let docs = "GET\n/channels/[{channel.id}](https://docs.discord.com/channel)/pins\n```txt\nGET /example\n```";
    assert_eq!(routes(docs), routes("GET /channels/{channel_id}/pins"));
}
