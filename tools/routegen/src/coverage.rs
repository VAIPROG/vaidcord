//! Compare the shared schema and reviewed manual bindings with a pinned API inventory.
use crate::schema::{Route, camel};
use std::{
    collections::{HashMap, HashSet},
    fmt::Write,
    fs,
    path::Path,
};

fn key(method: &str, path: &str) -> String {
    let path = path
        .split('/')
        .map(|p| {
            if p.starts_with('{') && p.ends_with('}') {
                "{}"
            } else {
                p
            }
        })
        .collect::<Vec<_>>()
        .join("/");
    format!("{method} {path}")
}

pub fn report(
    root: &Path,
    routes: &[Route],
    go_routes: &[Route],
    ts_routes: &[Route],
) -> Result<String, String> {
    let read = |path: &str| fs::read_to_string(root.join(path)).map_err(|e| format!("{path}: {e}"));
    let inventory = read("tools/discord-v10.txt")?;
    let mut rows = inventory.lines();
    let sha = rows.next().ok_or("missing OpenAPI commit")?;
    let shared: HashMap<_, _> = routes.iter().map(|r| (key(&r.verb, &r.path), r)).collect();
    let sources = [
        read("vaidcord-py/src/vaidcord/api_client.py")?
            + &read("vaidcord-py/src/vaidcord/oauth2.py")?,
        read("vaidcord-rust/src/client.rs")?,
        read("vaidcord-go/client.go")?,
    ];
    let hooks = [
        String::new(),
        read("vaidcord-rust/src/webhooks.rs")?,
        read("vaidcord-go/webhooks.go")?,
    ];
    let ts_hooks = read("vaidcord-ts/webhooks.ts")?;
    let mut totals = [0usize; 4];
    let go_map: HashMap<_, _> = go_routes
        .iter()
        .map(|r| (key(&r.verb, &r.path), camel(&r.name)))
        .collect();
    let ts_map: HashMap<_, _> = ts_routes
        .iter()
        .map(|r| (key(&r.verb, &r.path), crate::typescript::name(&r.name)))
        .collect();
    let bun = read("vaidcord-ts/index.ts")?;
    let mut common = 0;
    let mut matches = 0;
    let mut seen = HashSet::new();
    let mut table = String::from(
        "| REST operation | Python | Rust | Go | TypeScript |\n|---|---|---|---|---|\n",
    );
    for row in rows {
        let parts: Vec<_> = row.split_whitespace().collect();
        let [verb, path, python, rust, go] = parts[..] else {
            return Err(format!("invalid inventory: {row}"));
        };
        let id = key(verb, path);
        if !seen.insert(id.clone()) {
            return Err(format!("duplicate: {id}"));
        }
        let mut names = [python.to_owned(), rust.to_owned(), go.to_owned()];
        if let Some(route) = shared.get(&id) {
            matches += 1;
            names = [route.name.clone(), route.name.clone(), camel(&route.name)];
        } else {
            for (i, name) in names.iter().enumerate() {
                let prefix = ["async def ", "pub async fn ", "func (c *Client) "][i];
                let found = match (i, name.split_once('.')) {
                    (1, Some(("webhook", method))) => {
                        hooks[i].contains(&format!("pub async fn {method}("))
                    }
                    (2, Some(("Webhook", method))) => {
                        hooks[i].contains(&format!("func (h WebhookClient) {method}("))
                    }
                    _ => {
                        sources[i].contains(&format!("{prefix}{name}("))
                            || hooks[i].contains(&format!("{prefix}{name}("))
                    }
                };
                if name != "-" && !found {
                    return Err(format!("stale binding {name} for {id}"));
                }
            }
        }
        if let Some(method) = go_map.get(&id) {
            names[2] = method.clone();
        }
        let mut names = names.to_vec();
        let ts = match ts_map.get(&id) {
            Some(method) => format!("rest.{method}"),
            None if rust.starts_with("webhook.") => {
                let method = crate::typescript::name(&rust["webhook.".len()..]);
                if !ts_hooks.contains(&format!("  {method}(")) {
                    return Err(format!("stale webhook binding for {id}"));
                }
                format!("webhook.{method}")
            }
            None if path == "/invites/{code}/target-users" => {
                let method = crate::typescript::name(rust);
                if !bun.contains(&format!(" {method}(")) {
                    return Err(format!("missing {method}"));
                }
                method
            }
            None if path == "/interactions/{interaction_id}/{interaction_token}/callback"
                && verb == "POST"
                && bun.contains("  respond(") =>
            {
                "respond".into()
            }
            None if verb == "GET"
                && path == "/oauth2/userinfo"
                && bun.contains("  getUserInfo(") =>
            {
                "getUserInfo".into()
            }
            None if verb == "GET"
                && path == "/oauth2/@me"
                && bun.contains("  getCurrentAuthorization(") =>
            {
                "getCurrentAuthorization".into()
            }
            None if verb == "GET"
                && path == "/guilds/{guild_id}/widget.png"
                && bun.contains("  getGuildWidgetPng(") =>
            {
                "getGuildWidgetPng".into()
            }
            None => "-".into(),
        };
        names.push(ts);
        if names.iter().all(|n| n != "-") {
            common += 1;
        }
        write!(table, "| `{verb} {path}` |").unwrap();
        for (i, n) in names.iter().enumerate() {
            if n == "-" {
                table.push_str(" — |");
            } else {
                totals[i] += 1;
                write!(table, " `{n}` |").unwrap();
            }
        }
        table.push('\n');
    }
    let n = seen.len();
    if n == 0 {
        return Err("empty inventory".into());
    }
    let mut out = format!(
        "![VaidCord API routes](../docs/assets/routegen.webp)\n\n# Discord API coverage\n\nGenerated by [routegen](README.md) from the [Discord v10 preview schema](https://github.com/discord/discord-api-spec/blob/{sha}/specs/openapi.json).\n\n| REST surface | Matched | Coverage | Missing |\n|---|---:|---:|---:|\n"
    );
    for (label, count) in ["Python", "Rust", "Go", "TypeScript", "All four"]
        .into_iter()
        .zip(totals.into_iter().chain([common]))
    {
        writeln!(
            out,
            "| {label} | {count}/{n} | {:.1}% | {} |",
            100. * count as f64 / n as f64,
            n - count
        )
        .unwrap();
    }
    writeln!(out,"\n{matches} of {} shared routes match the snapshot. Count one helper per HTTP verb and normalized path. Parameter names, aliases and query combinations do not add operations. The denominator includes deprecated, OAuth and partner routes. A match says nothing about permission grants, request options, model completeness or live verification. Raw HTTP calls are excluded. Manual bindings are reviewed in [the inventory](discord-v10.txt).\n",routes.len()).unwrap();
    let python = read("vaidcord-py/src/vaidcord/types/__init__.py")?;
    let rust = read("vaidcord-rust/src/events.rs")?;
    let go = read("vaidcord-go/router.go")?
        + &read("vaidcord-go/updates.go")?
        + &read("vaidcord-go/dispatch.go")?;
    let ts_events = read("vaidcord-ts/dispatch.ts")?;
    let parser = read("vaidcord-go/bot.go")?;
    let mut gateway = String::from(
        "| Dispatch | Python name | Rust model | Go model | TypeScript handler |\n|---|---|---|---|---|\n",
    );
    let mut counts = [0usize; 4];
    let events = read("tools/gateway-events.txt")?;
    let mut event_names = HashSet::new();
    for event in events.lines() {
        if event.is_empty() || !event_names.insert(event) {
            return Err(format!("empty or duplicate Gateway event: {event}"));
        }
        let quoted = format!("\"{event}\"");
        let py = python.contains(&format!("= {quoted}"));
        let rs = rust.contains(&format!("{quoted} =>"));
        let typed = go
            .lines()
            .filter(|line| line.ends_with(&quoted))
            .filter_map(|line| line.trim_start_matches("const ").split_whitespace().next())
            .any(|name| {
                parser
                    .lines()
                    .filter(|line| line.trim_start().starts_with("case "))
                    .any(|line| {
                        line.split(|c: char| !c.is_alphanumeric())
                            .any(|t| t == name)
                    })
            });
        write!(gateway, "| `{event}` |").unwrap();
        let ts = ts_events
            .lines()
            .any(|l| l.trim_start().starts_with(&format!("{event}: ")));
        for (i, yes) in [py, rs, typed, ts].into_iter().enumerate() {
            if yes {
                counts[i] += 1;
                gateway.push_str(" yes |")
            } else {
                gateway.push_str(" — |")
            }
        }
        gateway.push('\n');
    }
    writeln!(out,"## Gateway\n\n{} [receive events](https://docs.discord.com/developers/events/gateway-events#receive-events) excluding Hello, Reconnect and Invalid Session control frames. Python declares {} event names. Rust decodes {} dispatch names into dedicated variants and Go decodes {} into dedicated fields. TypeScript exposes {} typed handler names. Models cover selected fields. These counts measure dispatch support, not protocol opcodes, intents, full payload schemas or live verification. See [Gateway examples](../docs/updates.md).\n\n{gateway}\n## REST methods\n\n{table}",events.lines().count(),counts[0],counts[1],counts[2],counts[3]).unwrap();
    Ok(format!("{}\n", out.trim_end()))
}

#[test]
fn ids_are_normalized_but_literal_paths_and_verbs_stay_distinct() {
    assert_eq!(key("GET", "/users/{id}"), key("GET", "/users/{user_id}"));
    assert_ne!(key("GET", "/users/@me"), key("GET", "/users/{id}"));
    assert_ne!(key("GET", "/users/{id}"), key("PATCH", "/users/{id}"));
}
