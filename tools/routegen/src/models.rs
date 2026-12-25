use crate::schema::{Kind, Route, Shape, camel, identifier};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashSet},
    fmt::Write,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Model {
    fields: BTreeMap<String, String>,
    example: BTreeMap<String, Value>,
    routes: BTreeMap<String, BTreeMap<String, String>>,
}
pub type Models = BTreeMap<String, Model>;

fn types(kind: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match kind.trim_end_matches('?') {
        "id" | "str" => ("string", "String", "string"),
        "ids" => ("[]string", "Vec<String>", "array"),
        "uint" => ("uint64", "u64", "integer"),
        "float" => ("float64", "f64", "number"),
        "bool" => ("bool", "bool", "boolean"),
        _ => return None,
    })
}

fn valid_id(value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|s| s.parse::<u64>().is_ok_and(|n| n > 0 && n.to_string() == s))
}

pub fn parse(text: &str, routes: &[Route]) -> Result<Models, String> {
    let models: Models = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let mut seen = HashSet::new();
    for (name, m) in &models {
        if !name.starts_with(|c: char| c.is_ascii_uppercase())
            || !name.bytes().all(|c| c.is_ascii_alphanumeric())
            || m.fields.is_empty()
            || m.routes.is_empty()
        {
            return Err(format!("invalid or empty model {name}"));
        }
        let mut fields = HashSet::new();
        for (key, kind) in &m.fields {
            let base = kind.strip_suffix('?').unwrap_or(kind);
            let value = m.example.get(key).unwrap_or(&Value::Null);
            let valid = match base {
                "id" => valid_id(value),
                "ids" => value.as_array().is_some_and(|xs| xs.iter().all(valid_id)),
                "str" => value.is_string(),
                "float" => value.is_number(),
                "bool" => value.is_boolean(),
                "uint" => value.is_u64(),
                _ => return Err(format!("{name}.{key}: unknown type {kind}")),
            };
            if (key != "type" && !identifier(key))
                || !fields.insert(camel(key))
                || !(valid || (value.is_null() && kind.ends_with('?')))
            {
                return Err(format!("{name}.{key}: invalid field or example for {kind}"));
            }
        }
        if m.example.keys().any(|k| !m.fields.contains_key(k)) {
            return Err(format!("{name}: undeclared example field"));
        }
        for (op, bindings) in &m.routes {
            let Some(r) = routes.iter().find(|r| &r.name == op) else {
                return Err(format!("{name}: unknown route {op}"));
            };
            if !seen.insert(op) || r.verb != "GET" || r.result == Shape::Empty || r.body {
                return Err(format!("{name}: duplicate or unsupported route {op}"));
            }
            for (field, id) in bindings {
                if !id.ends_with("_id")
                    || !r.ids.contains(id)
                    || !matches!(m.fields.get(field).map(String::as_str), Some("id" | "id?"))
                {
                    return Err(format!("{op}: invalid binding {field} = {id}"));
                }
            }
        }
    }
    Ok(models)
}

pub fn variants<'a>(
    routes: &'a [Route],
    models: &'a Models,
) -> impl Iterator<Item = (&'a Route, Option<&'a str>)> {
    routes.iter().flat_map(|r| {
        std::iter::once((r, None)).chain(
            models
                .iter()
                .filter(move |(_, m)| m.routes.contains_key(&r.name))
                .map(move |(name, _)| (r, Some(name.as_str()))),
        )
    })
}

pub fn structs(models: &Models, rust: bool) -> String {
    let mut out = String::new();
    for (name, m) in models {
        if rust {
            writeln!(
                out,
                "#[derive(Debug,Clone,serde::Deserialize,serde::Serialize)]\npub struct {name} {{"
            )
            .unwrap();
        } else {
            writeln!(out, "type {name} struct {{").unwrap();
        }
        for (key, kind) in &m.fields {
            let (go, rs, _) = types(kind).unwrap();
            let optional = kind.ends_with('?');
            if rust {
                let field = if key == "type" { "r#type" } else { key };
                let ty = if optional {
                    format!("Option<{rs}>")
                } else {
                    rs.into()
                };
                writeln!(out, "pub {field}: {ty},").unwrap();
            } else {
                writeln!(
                    out,
                    "{} {}{go} `json:\"{key}\"`",
                    camel(key),
                    if optional { "*" } else { "" }
                )
                .unwrap();
            }
        }
        out.push_str("}\n\n");
    }
    out
}

pub fn enrich(doc: &mut Value, models: &Models, routes: &[Route]) {
    for (name, m) in models {
        let mut schema = json!({"type":"object","properties":{},"examples":[m.example]});
        let mut required = vec![];
        for (key, kind) in &m.fields {
            let ty = types(kind).unwrap().2;
            let mut field = if kind.ends_with('?') {
                json!({"type":[ty,"null"]})
            } else {
                required.push(key);
                json!({"type":ty})
            };
            match kind.trim_end_matches('?') {
                "id" => field["pattern"] = json!("^[1-9][0-9]{0,19}$"),
                "ids" => field["items"] = json!({"type":"string","pattern":"^[1-9][0-9]{0,19}$"}),
                "uint" => field["minimum"] = json!(0),
                _ => {}
            }
            schema["properties"][key] = field;
        }
        schema["required"] = json!(required);
        doc["components"]["schemas"][name] = schema;
        for r in routes.iter().filter(|r| m.routes.contains_key(&r.name)) {
            let item = json!({"$ref":format!("#/components/schemas/{name}")});
            doc["paths"][&r.path]["get"]["responses"]["2XX"]["content"]["application/json"]["schema"] =
                if r.result == Shape::List {
                    json!({"type":"array","items":item})
                } else {
                    item
                };
        }
    }
}

pub fn python(models: &Models, routes: &[Route]) -> String {
    let mut out = String::from(
        "# Generated by tools/routegen. DO NOT EDIT.\nfrom __future__ import annotations\n\nfrom typing import TYPE_CHECKING\n\nfrom vaidcord.types.resources import (\n",
    );
    let mut names: Vec<_> = models.keys().collect();
    names.sort_by_key(|n| (n.to_ascii_uppercase() != **n, n.to_ascii_lowercase()));
    for name in names {
        writeln!(out, "    {name},").unwrap();
    }
    out.push_str(")\n\nif TYPE_CHECKING:\n    from vaidcord.api_client import APIClient\n\n\nclass TypedResources:\n    def __init__(self, client: APIClient) -> None:\n        self._client = client\n");
    let mut fixtures = String::from(
        "\n\n# Path, example JSON, path bindings, list response.\nRESOURCE_FIXTURES: dict[str, tuple[str, str, dict[str, str], bool]] = {\n",
    );
    for (r, name) in variants(routes, models) {
        let Some(name) = name else { continue };
        let m = &models[name];
        let op = &r.name;
        let list = r.result == Shape::List;
        let mut args = r
            .ids
            .iter()
            .map(|id| {
                format!(
                    ", {id}: {}",
                    if crate::schema::text_segment(id) {
                        "str"
                    } else {
                        "int"
                    }
                )
            })
            .collect::<String>();
        let mut params = r.ids.clone();
        let mut setup = String::new();
        if !r.query.is_empty() {
            args.push_str(", *");
            setup.push_str("        query: dict[str, object] = {}\n");
            for field in &r.query {
                let key = &field.name;
                let ty = match field.kind {
                    Kind::Id | Kind::Uint => "int",
                    Kind::Ids => "list[int | str]",
                    Kind::Strings => "list[str]",
                    Kind::Text => "str",
                    Kind::Bool => "bool",
                };
                let default = if field.required { "" } else { " | None = None" };
                write!(args, ",\n        {key}: {ty}{default}").unwrap();
                if field.required {
                    writeln!(setup, "        query[\"{key}\"] = {key}").unwrap();
                } else {
                    writeln!(
                        setup,
                        "        if {key} is not None:\n            query[\"{key}\"] = {key}"
                    )
                    .unwrap();
                }
            }
            args.push_str(",\n    ");
            params.push("**query".into());
        }
        let call = format!("await self._client.{op}({})", params.join(", "));
        let (ty, body) = if list {
            (
                format!("list[{name}]"),
                format!("[{name}.from_payload(item) for item in {call}]"),
            )
        } else {
            (name.into(), format!("{name}.from_payload({call})"))
        };
        writeln!(
            out,
            "\n    async def {op}(self{args}) -> {ty}:\n{setup}        return {body}"
        )
        .unwrap();
        let example = serde_json::to_string(&m.example).unwrap();
        writeln!(
            fixtures,
            "    \"{op}\": ({:?}, {}, {:?}, {}),",
            r.path,
            json!(example),
            m.routes[op],
            if list { "True" } else { "False" }
        )
        .unwrap();
    }
    out + &fixtures + "}\n"
}

pub fn docs(models: &Models, routes: &[Route]) -> String {
    let mut out = String::from(
        "![The VaidCord heroine and robot trace three API routes](../docs/assets/routegen.webp)\n\n[VaidCord](../README.md) · [Local setup](../docs/local.md) · [Reactions](../docs/reactions.md)\n\n# REST response models\n\nGenerated from [models.json](models.json) and [routes.txt](routes.txt). Each example shows one item. List endpoints return an array of these items. A question mark means the field can be absent or null. Discord sends snowflakes as strings. Python converts them to integers. TypeScript returns JSON and has no typed model adapter yet.\n",
    );
    for (name, m) in models {
        writeln!(
            out,
            "\n## {name}\n\n| GET | Python | Go | Rust | TypeScript (JSON) |\n| --- | --- | --- | --- | --- |"
        )
        .unwrap();
        for r in routes.iter().filter(|r| m.routes.contains_key(&r.name)) {
            writeln!(
                out,
                "| `{}` | `typed.{}` | `{}Typed` | `{}_typed` | `rest.{}` |",
                r.path,
                r.name,
                camel(&r.name),
                r.name,
                crate::typescript::name(&r.name)
            )
            .unwrap();
        }
        writeln!(
            out,
            "\n{}\n\n```json\n{}\n```",
            m.fields
                .iter()
                .map(|(k, t)| format!("`{k}: {t}`"))
                .collect::<Vec<_>>()
                .join(", "),
            serde_json::to_string_pretty(&m.example).unwrap()
        )
        .unwrap();
    }
    out
}
