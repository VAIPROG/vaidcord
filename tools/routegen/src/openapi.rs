use crate::schema::{Kind, Route, Shape};
use serde_json::{Value, json};

fn schema(kind: Kind) -> Value {
    match kind {
        Kind::Id => json!({"type":"string","pattern":"^[0-9]+$"}),
        Kind::Uint => json!({"type":"integer","minimum":0}),
        Kind::Bool => json!({"type":"boolean"}),
        Kind::Text => json!({"type":"string"}),
    }
}

pub fn export(routes: &[Route]) -> Value {
    let mut doc = json!({
        "openapi":"3.1.0",
        "info":{"title":"VaidCord shared Discord REST routes","version":"10"},
        "servers":[{"url":"https://discord.com/api/v10"}],
        "components":{"securitySchemes":{"bot":{"type":"apiKey","in":"header","name":"Authorization","description":"Bot token with the Bot prefix"}}},
        "security":[{"bot":[]}],
        "paths":{}
    });
    for r in routes {
        let mut params: Vec<_> = r
            .ids
            .iter()
            .map(|id| json!({"name":id,"in":"path","required":true,"schema":schema(Kind::Id)}))
            .collect();
        params.extend(r.query.iter().map(
            |f| json!({"name":f.name,"in":"query","required":f.required,"schema":schema(f.kind)}),
        ));
        let mut op = json!({"operationId":r.name,"parameters":params,"responses":{}});
        if r.body {
            op["requestBody"] = json!({"required":true,"content":{"application/json":{"schema":{"type":"object"}}}});
        }
        if r.result == Shape::Empty {
            op["responses"]["204"] = json!({"description":"No content"});
        } else {
            let shape = if r.result == Shape::List {
                json!({"type":"array","items":{"type":"object"}})
            } else {
                json!({"type":"object"})
            };
            op["responses"]["2XX"] =
                json!({"description":"Success","content":{"application/json":{"schema":shape}}});
        }
        doc["paths"][&r.path][r.verb.to_ascii_lowercase()] = op;
    }
    doc
}
