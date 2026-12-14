use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

struct Project(PathBuf);
impl Project {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("routegen-{}-{name}", std::process::id()));
        fs::create_dir(&root).unwrap();
        for path in ["tools", "vaidcord-go", "vaidcord-rust/src"] {
            fs::create_dir_all(root.join(path)).unwrap();
        }
        let project = Self(root);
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
        &["--target", "python"][..],
        &["--list", "--check"],
        &["--schema"],
        &["--unknown"],
    ] {
        assert!(!p.run(options).status.success());
    }
}
