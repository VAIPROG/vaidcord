"""Build ephemeral, typed permission-denial tests from routegen signatures."""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def path(template):
    return "/api/v10" + re.sub(r"\{[^}]+\}", "42", template)


def rust():
    sdk = ROOT / "vaidcord-rust"
    source = (sdk / "src/resources_gen.rs").read_text()
    queries = {}
    for name, fields in re.findall(r"pub struct (\w+Query) \{(.*?)\}", source, re.S):
        values = {"String": '"42".into()', "u64": "42", "bool": "false",
                  "Vec<u64>": "vec![42]", "Vec<String>": 'vec!["42".into()]'}
        opts = [f"{field}: Some({values[typ]})" for field, typ in
                re.findall(r"pub (\w+): Option<(.+)>," , fields)]
        if "pub query: String" in fields:
            opts.append('query: "42".into()')
        queries["&"+name] = "&"+name+"{"+",".join(opts)+"}"
    args = {"u64": "42", "&str": '"42"', "&Value": "&serde_json::json!({})", **queries}
    tests = []
    for verb, url, method, params in re.findall(
        r"/// `(\w+) ([^`]+)`\s+pub async fn (\w+)\((.*?)\) ->", source, re.S
    ):
        values = ",".join(args[t] for t in re.findall(r": ([^,\n]+)", params))
        tests.append(f'denied!({method}({values}), "{verb} {path(url)}");')
    assert len(tests) >= 199
    # The handwritten helpers also have to return Discord's error code
    # before attempting to decode their strongly typed success bodies.
    client = (sdk / "src/client.rs").read_text()
    args.update({"impl std::fmt::Display": "42", "u8": "10", "u16": "10", "u32": "0",
                 "&MessagePayload": '&vaidcord::MessagePayload::text("test")',
                 "&InteractionResponse": "&vaidcord::InteractionResponse::deferred()",
                 "crate::ReactionQuery": "vaidcord::ReactionQuery::default()",
                 "&[&str]": '&["test"]', "&[u64]": "&[42]", "&[Value]": "&[]", "bool": "false"})
    for method, params in re.findall(r"pub async fn (\w+)\((.*?)\) ->", client, re.S):
        values = ",".join(args[t] for t in re.findall(r": ([^,\n]+)", params))
        if method == "get_guild_widget_png":
            values = '42,"shield"'
        tests.append(f'denied!({method}({values}), "{method}");')
    with (sdk / "tests/permission_matrix.rs").open("w") as out:
        out.write('''use tokio::{io::{AsyncReadExt,AsyncWriteExt},net::TcpListener};
use vaidcord::{Client, Config, Error, resources::*};
''')
        for i in range(0, len(tests), 15):
            out.write(f"#[tokio::test]\nasync fn denied_{i}() {{\n")
            out.write(r'''
let listener=TcpListener::bind("127.0.0.1:0").await.unwrap();
let mut config=Config::new("fixture");
config.base_url=format!("http://{}/api",listener.local_addr().unwrap());
let api=Client::new(config);
macro_rules! denied {
 ($call:ident($($args:expr),*),$route:literal)=>{{
    let server=async {
        let (mut stream,_)=listener.accept().await.unwrap();
        let mut bytes=Vec::new();
        while !bytes.windows(4).any(|w| w==b"\r\n\r\n"){
            assert!(stream.read_buf(&mut bytes).await.unwrap()>0);
        }
        let text=String::from_utf8_lossy(&bytes);
        let first=text.lines().next().unwrap().split(" HTTP/").next().unwrap();
        if $route.contains(' '){
            assert_eq!(first.split('?').next().unwrap(),$route);
        }else{
            assert!(first.contains(" /api/v10/"),$route);
        }
        let body=r#"{"code":50013,"message":"Missing Permissions"}"#;
        stream.write_all(format!("HTTP/1.1 403 Forbidden\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",body.len(),body).as_bytes()).await.unwrap();
    };
    let (result,())=tokio::time::timeout(std::time::Duration::from_secs(5),async{tokio::join!(async {api.$call($($args),*).await},server)}).await.expect($route);
    assert!(matches!(result,Err(Error::Api{status,code:Some(50013),..}) if status.as_u16()==403),$route);
 }}
}
''')
            out.write("\n".join(tests[i:i+15])+"\n}\n")


def go():
    sdk = ROOT / "vaidcord-go"
    source = (sdk / "resources_gen.go").read_text()
    args = {"string": '"42"', "map[string]any": "map[string]any{}", "context.Context": "t.Context()"}
    for name, fields in re.findall(r"type (\w+Query) struct \{(.*?)\}", source, re.S):
        values = {"*string": 'QueryParam("42")', "*uint64": "QueryParam(uint64(42))",
                  "*bool": "QueryParam(false)", "*[]string": 'QueryParam([]string{"42"})', "string": '"42"'}
        opts = [f"{field}: {values[typ]}" for field, typ in re.findall(r"(\w+)\s+(\S+)", fields)]
        args[name] = name+"{"+",".join(opts)+"}"
    tests = []
    for method, verb, url, params, result in re.findall(
        r"// (\w+) calls (\w+) (\S+)\.\nfunc \(c \*Client\) \w+\((.*?)\) (.*?) \{", source
    ):
        values = ",".join(args[p.split()[-1]] for p in params.split(", "))
        lhs = "_,err" if "," in result else "err"
        tests.append(f'check("{verb} {path(url)}",func() error{{{lhs}:=api.{method}({values});return err}})')
    assert len(tests) >= 199
    (sdk / "permission_matrix_test.go").write_text('''package vaidcord
import ("testing";"net/http";"net/http/httptest";"errors";"io")
func TestPermissionMatrix(t *testing.T){
 seen:=make(chan string,1)
 server:=httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter,r *http.Request){
 seen<-r.Method+" "+r.URL.Path
 w.Header().Set("Content-Type","application/json")
 w.WriteHeader(403)
 io.WriteString(w,`{"code":50013,"message":"Missing Permissions"}`)
 }))
 defer server.Close()
 api:=NewClient(Config{Token:"fixture",BaseURL:server.URL+"/api"},server.Client())
 check:=func(route string, call func()error){
 t.Helper()
 err:=call()
 var apiErr *APIError
 if !errors.As(err,&apiErr)||apiErr.Code!=50013||apiErr.StatusCode!=403{t.Fatal(route,err)}
 if actual:=<-seen;actual!=route{t.Fatal(route,actual)}
 }
'''+"\n".join(tests)+"\n}\n")


if __name__ == "__main__":
    {"go": go, "rust": rust}[sys.argv[1]]()
