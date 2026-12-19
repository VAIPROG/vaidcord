use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

struct Project(PathBuf);
impl Project {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("routegen-{}-{name}", std::process::id()));
        fs::create_dir(&root).unwrap();
        for path in ["tools", "vaidcord-go", "vaidcord-rust/src", "vaidcord-ts"] {
            fs::create_dir_all(root.join(path)).unwrap();
        }
        let project = Self(root);
        fs::write(project.0.join("tools/models.json"), "{}").unwrap();
        project.schema("list_items GET /items/{guild_id} - list q:str! limit:uint\nremove_item DELETE /items/{guild_id} - empty\n");
        project
    }
    fn schema(&self, data: &str) {
        fs::write(self.0.join("tools/routes.txt"), data).unwrap();
    }
    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_vaidcord-routegen"))
            .arg("--root")
            .arg(&self.0)
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap()
    }
    fn ok(&self, args: &[&str]) -> String {
        let output = self.run(args);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    }
}
impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn repeatable_and_check_never_writes() {
    let p = Project::new("repeat");
    let go = p.0.join("vaidcord-go/resources_gen.go");
    assert!(!p.run(&["--check"]).status.success());
    assert!(!go.exists());
    p.ok(&["--target", "go"]);
    assert!(go.exists());
    assert!(!p.0.join("vaidcord-rust/src/resources_gen.rs").exists());
    p.ok(&["--target", "rust"]);
    p.ok(&["--target", "typescript"]);
    let ts = fs::read_to_string(p.0.join("vaidcord-ts/resources.gen.ts")).unwrap();
    assert!(ts.contains("listItems: (guildId: string, query: { q: string; limit?: number })"));
    p.ok(&["--check"]);
    assert!(p.ok(&[]).contains("0 files updated"));
    fs::write(&go, "stale").unwrap();
    assert!(!p.run(&["--check"]).status.success());
    assert_eq!(fs::read_to_string(&go).unwrap(), "stale");
    p.schema("bad GET /items/{foo} - list");
    assert!(!p.run(&[]).status.success());
    assert_eq!(fs::read_to_string(go).unwrap(), "stale");
}

#[test]
fn compare_handles_additions_and_reports_all_changes() {
    let p = Project::new("compare");
    fs::write(
        p.0.join("old.txt"),
        "remove_item DELETE /items/{guild_id} - empty",
    )
    .unwrap();
    assert!(
        p.ok(&["--compare", "old.txt"])
            .contains("1 unchanged, 1 added")
    );
    fs::copy(p.0.join("tools/routes.txt"), p.0.join("old.txt")).unwrap();
    p.schema("list_items GET /items/{guild_id} - list q:str");
    let output = p.run(&["--compare", "old.txt"]);
    assert!(!output.status.success());
    let errors = String::from_utf8(output.stderr).unwrap();
    assert!(errors.contains("removed remove_item") && errors.contains("changed list_items"));
}

#[test]
fn openapi_keeps_both_verbs_and_parameter_types() {
    let p = Project::new("spec");
    let doc: Value = serde_json::from_str(&p.ok(&["--openapi"])).unwrap();
    let path = &doc["paths"]["/items/{guild_id}"];
    assert_eq!(path["get"]["operationId"], "list_items");
    assert!(path["delete"]["responses"]["204"].is_object());
    let params = &path["get"]["parameters"];
    assert_eq!(params[0]["in"], "path");
    assert_eq!(params[1]["required"], true);
    assert_eq!(params[2]["required"], false);
    assert_eq!(params[2]["schema"]["type"], "integer");
    assert!(!p.0.join("vaidcord-go/resources_gen.go").exists());
}

#[test]
fn invalid_options_fail() {
    let p = Project::new("flags");
    for options in [
        &["--target", "ruby"][..],
        &["--list", "--check"],
        &["--schema"],
        &["--unknown"],
    ] {
        assert!(!p.run(options).status.success());
    }
}

#[test]
fn typed_routes_share_examples_and_reject_invalid_bindings() {
    let p = Project::new("models");
    p.schema("list_stickers GET /guilds/{guild_id}/stickers - list\n");
    let file = p.0.join("tools/models.json");
    let valid = serde_json::json!({"Sticker":{
        "fields":{"id":"id","guild_id":"id?","available":"bool"},
        "example":{"id":"1234567890123456789","available":false},
        "routes":{"list_stickers":{"guild_id":"guild_id"}}
    }});
    fs::write(&file, valid.to_string()).unwrap();
    fs::create_dir_all(p.0.join("vaidcord-py/src/vaidcord")).unwrap();
    p.ok(&[]);
    let doc: Value = serde_json::from_str(&p.ok(&["--openapi"])).unwrap();
    assert_eq!(
        doc["components"]["schemas"]["Sticker"]["examples"][0],
        valid["Sticker"]["example"]
    );
    assert_eq!(
        doc["paths"]["/guilds/{guild_id}/stickers"]["get"]["responses"]["2XX"]["content"]["application/json"]
            ["schema"]["items"]["$ref"],
        "#/components/schemas/Sticker"
    );
    let py = p.0.join("vaidcord-py/src/vaidcord/resources_gen.py");
    assert!(
        fs::read_to_string(&py)
            .unwrap()
            .contains("-> list[Sticker]")
    );
    fs::write(&py, "stale").unwrap();
    assert!(!p.run(&["--target", "python", "--check"]).status.success());
    for (path, value) in [
        ("/Sticker/example/id", serde_json::json!(22)),
        (
            "/Sticker/example/id",
            serde_json::json!("18446744073709551616"),
        ),
        ("/Sticker/example/available", Value::Null),
        (
            "/Sticker/routes/list_stickers/guild_id",
            serde_json::json!("user_id"),
        ),
        ("/Sticker/fields/id", serde_json::json!("mystery")),
    ] {
        let mut invalid = valid.clone();
        *invalid.pointer_mut(path).unwrap() = value;
        fs::write(&file, invalid.to_string()).unwrap();
        assert!(!p.run(&[]).status.success(), "{path}");
        assert_eq!(fs::read_to_string(&py).unwrap(), "stale");
    }
}

#[test]
fn typed_query_and_snowflake_arrays() {
    let p = Project::new("arrays");
    p.schema("list_items GET /items/{guild_id} - list active:bool\n");
    let file = p.0.join("tools/models.json");
    let mut model = serde_json::json!({"Item":{
        "fields":{"roles":"ids?"},
        "example":{"roles":["123456789012345681"]},
        "routes":{"list_items":{}}
    }});
    fs::write(&file, model.to_string()).unwrap();
    let doc: Value = serde_json::from_str(&p.ok(&["--openapi"])).unwrap();
    assert_eq!(
        doc["components"]["schemas"]["Item"]["properties"]["roles"]["items"]["type"],
        "string"
    );
    model["Item"]["example"]["roles"] = serde_json::json!(["123", 12]);
    fs::write(&file, model.to_string()).unwrap();
    assert!(!p.run(&["--validate"]).status.success());
}
