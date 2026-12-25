use std::collections::{HashMap, HashSet};

/// Provider account identifiers are opaque strings, even when named *_id.
pub fn text_segment(id: &str) -> bool {
    id.ends_with("_code") || matches!(id, "provider_type" | "provider_issued_user_id")
}

#[derive(Debug, PartialEq, Eq)]
pub enum Shape {
    Object,
    List,
    Empty,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Id,
    Ids,
    Strings,
    Uint,
    Bool,
    Text,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub kind: Kind,
    pub required: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Route {
    pub name: String,
    pub verb: String,
    pub path: String,
    pub ids: Vec<String>,
    pub body: bool,
    pub result: Shape,
    pub query: Vec<Field>,
}

pub fn camel(name: &str) -> String {
    name.split('_')
        .map(|part| match part {
            "id" | "sku" | "url" => part.to_ascii_uppercase(),
            "ids" => "IDs".into(),
            _ => part[..1].to_ascii_uppercase() + &part[1..],
        })
        .collect()
}

pub fn identifier(s: &str) -> bool {
    const RESERVED: &str = "as async await break const continue crate dyn else enum extern false fn \
        for if impl in let loop match mod move mut pub ref return self static struct super trait true \
        type unsafe use where while abstract become box do final macro override priv typeof unsized \
        virtual yield try gen union";
    s.split('_').all(|part| {
        part.starts_with(|c: char| c.is_ascii_lowercase())
            && part
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    }) && !RESERVED.split_whitespace().any(|word| word == s)
}

fn parse_row(row: &str) -> Result<Route, String> {
    let fields: Vec<_> = row.split_whitespace().collect();
    let [name, verb, path, body, result, query @ ..] = fields.as_slice() else {
        return Err("expected name, verb, path, body and response".into());
    };
    let (name, verb, path) = (*name, *verb, *path);
    if !identifier(name) {
        return Err(format!("invalid method name {name}"));
    }
    if !matches!(verb, "GET" | "POST" | "PUT" | "PATCH" | "DELETE") {
        return Err(format!("unknown HTTP verb {verb}"));
    }
    let body = match *body {
        "-" => false,
        "body" if verb != "GET" => true,
        _ => return Err(format!("invalid request body {body} for {verb}")),
    };
    let result = match *result {
        "object" => Shape::Object,
        "list" => Shape::List,
        "empty" => Shape::Empty,
        _ => return Err(format!("unknown response shape {result}")),
    };
    let mut ids = Vec::new();
    let mut names = HashSet::new();
    for part in path
        .strip_prefix('/')
        .ok_or("path must start with /")?
        .split('/')
    {
        if let Some(id) = part.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
            if !identifier(id)
                || !(id.ends_with("_id") || text_segment(id))
                || !names.insert(camel(id))
            {
                return Err(format!("invalid or repeated path parameter {id}"));
            }
            ids.push(id.to_owned());
        } else if part.is_empty()
            || matches!(part, "." | "..")
            || !part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_@.".contains(&b))
        {
            return Err(format!("invalid path segment {part:?}"));
        }
    }
    let mut params = Vec::new();
    for spec in query {
        let (field, ty) = spec
            .split_once(':')
            .ok_or_else(|| format!("expected field:type, got {spec}"))?;
        if !(identifier(field) || (field == "type" && path.ends_with("/reactions/{emoji_code}")))
            || !names.insert(camel(field))
        {
            return Err(format!("invalid or repeated parameter {field}"));
        }
        let kind = match ty.strip_suffix('!').unwrap_or(ty) {
            "id" => Kind::Id,
            "ids" => Kind::Ids,
            "strings" => Kind::Strings,
            "uint" => Kind::Uint,
            "bool" => Kind::Bool,
            "str" => Kind::Text,
            _ => return Err(format!("unknown parameter type {ty}")),
        };
        params.push(Field {
            name: field.into(),
            kind,
            required: ty.ends_with('!'),
        });
    }
    Ok(Route {
        name: name.into(),
        verb: verb.into(),
        path: path.into(),
        ids,
        body,
        result,
        query: params,
    })
}

pub fn parse(text: &str) -> Result<Vec<Route>, String> {
    let mut routes = Vec::new();
    let mut seen = HashMap::new();
    let mut errors = Vec::new();
    for (index, row) in text.lines().enumerate() {
        let line = index + 1;
        match parse_row(row) {
            Err(error) => errors.push(format!("line {line}: {error}")),
            Ok(route) => {
                let normalized = route
                    .path
                    .split('/')
                    .map(|p| if p.starts_with('{') { "{}" } else { p })
                    .collect::<Vec<_>>()
                    .join("/");
                let mut keys = vec![camel(&route.name), format!("{} {normalized}", route.verb)];
                if !route.query.is_empty() {
                    keys.push(format!("{}Query", camel(&route.name)));
                }
                for key in keys {
                    if let Some(first) = seen.get(&key) {
                        errors.push(format!(
                            "line {line}: duplicate {key} (first on line {first})"
                        ))
                    } else {
                        seen.insert(key, line);
                    }
                }
                routes.push(route);
            }
        }
    }
    if text.is_empty() {
        errors.push("empty route table".into());
    }
    if errors.is_empty() {
        Ok(routes)
    } else {
        Err(errors.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diagnostics_are_aggregated() {
        let errors=parse("get_one GET /a/{item_id} - object\nget_two GET /a/{other_id} - list\nget_one GET /b - list\ninvalid TRACE /a - list").unwrap_err();
        for n in [2, 3, 4] {
            assert!(errors.contains(&format!("line {n}:")));
        }
    }
    #[test]
    fn invalid_templates_are_rejected() {
        for row in [
            "",
            "name GET /x//y - object",
            "type GET /a - object",
            "foo GET /a/.. - list",
            "foo GET /{x} - list",
            "foo GET /{x_id}/{x_id} - list",
            "foo GET /x body list",
            "foo GET /x - bad",
            "foo GET /x - list foo:int",
            "foo GET /x - list foo:id foo:str",
            "foo GET /a?q=x - list",
            "foo GET /a/{x_id - list",
        ] {
            assert!(parse(row).is_err(), "{row}");
        }
    }
}
