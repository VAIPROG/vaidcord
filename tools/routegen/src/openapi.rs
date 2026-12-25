use crate::schema::{Kind, Route, Shape};
use serde_json::{Value, json};

fn schema(kind: Kind) -> Value {
    match kind {
        Kind::Ids => json!({"type":"array","items":schema(Kind::Id)}),
        Kind::Strings => json!({"type":"array","items":schema(Kind::Text)}),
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
            .map(|id| json!({"name":id,"in":"path","required":true,"schema":if crate::schema::text_segment(id){json!({"type":"string","minLength":1,"not":{"enum":[".",".."]}})}else{schema(Kind::Id)}}))
            .collect();
        params.extend(r.query.iter().map(
            |f| json!({"name":f.name,"in":"query","required":f.required,"schema":schema(f.kind)}),
        ));
        let mut op = json!({"operationId":r.name,"parameters":params,"responses":{}});
        if r.body {
            op["requestBody"] = json!({"required":r.name != "delete_application_identity","content":{"application/json":{"schema":{"type":"object"}}}});
        }
        if r.result == Shape::Empty {
            op["responses"]["204"] = json!({"description":"No content"});
            if r.name == "update_application_identity_profile" {
                op["responses"]["201"] = json!({"description":"Profile created"});
            }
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

#[test]
fn template_codes_allow_letters_while_guild_ids_remain_numeric() {
    let routes = crate::schema::parse(
        "sync_guild_template PUT /guilds/{guild_id}/templates/{template_code} - object",
    )
    .unwrap();
    let doc = export(&routes);
    let params = &doc["paths"]["/guilds/{guild_id}/templates/{template_code}"]["put"]["parameters"];
    assert_eq!(params[0]["schema"]["pattern"], "^[0-9]+$");
    assert_eq!(
        params[1]["schema"],
        json!({"type":"string","minLength":1,"not":{"enum":[".",".."]}})
    );
}

#[test]
fn repeated_query_parameters_have_array_schemas() {
    let routes =
        crate::schema::parse("search GET /search - object author_id:ids has:strings").unwrap();
    let doc = export(&routes);
    let params = &doc["paths"]["/search"]["get"]["parameters"];
    assert_eq!(
        params[0]["schema"],
        json!({"type":"array","items":{"type":"string","pattern":"^[0-9]+$"}})
    );
    assert_eq!(
        params[1]["schema"],
        json!({"type":"array","items":{"type":"string"}})
    );
}
