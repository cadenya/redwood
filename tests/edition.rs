//! An API edition belongs to the wire contract, independently of package versions.

use redwood::backends::{
    golang::GoBackend, manifest, openapi_export::OpenApiBackend, python::PythonBackend,
    ruby::RubyBackend, typescript::TypeScriptBackend, Backend,
};

const SPEC: &str = r#"
openapi: 3.1.0
info:
  title: Inbox API
  version: '1.0'
  x-api-edition:
    header: Inbox-Edition
    date: '2028-02-29'
servers: [{url: 'https://inbox.example'}]
paths:
  /messages:
    get:
      operationId: MessageService_ListMessages
      tags: [MessageService]
      responses:
        '204': {description: OK}
"#;

fn lower(source: &str) -> anyhow::Result<redwood::ir::Api> {
    redwood::ir::lower::lower(&redwood::openapi::parse(source)?)
}

#[test]
fn sdk_defaults_and_curl_samples_use_the_same_edition() {
    let api = lower(SPEC).unwrap();
    let go = GoBackend {
        config: Default::default(),
    }
    .generate(&api)
    .unwrap();
    let py = PythonBackend {
        config: Default::default(),
    }
    .generate(&api)
    .unwrap();
    let rb = RubyBackend {
        config: Default::default(),
    }
    .generate(&api)
    .unwrap();
    let ts = TypeScriptBackend {
        config: Default::default(),
    }
    .generate(&api)
    .unwrap();
    assert!(go["core.go"].contains(r#"req.Header.Set("Inbox-Edition", "2028-02-29")"#));
    assert!(py["inbox/_core.py"].contains(r#""Inbox-Edition": "2028-02-29""#));
    assert!(rb["lib/inbox/core.rb"].contains(r#""Inbox-Edition" => "2028-02-29""#));
    assert!(
        ts["src/client.ts"].contains("'Inbox-Edition': '2028-02-29', ...options.defaultHeaders")
    );

    let doc = OpenApiBackend {
        spec_source: SPEC.into(),
        ts_config: Default::default(),
        go_config: Default::default(),
        py_config: Default::default(),
        rb_config: Default::default(),
        cli_config: Default::default(),
    }
    .generate(&api)
    .unwrap();
    assert!(doc["openapi.yml"].contains("Inbox-Edition: 2028-02-29"));
    let manifest: serde_json::Value =
        serde_json::from_str(&manifest::render(&api).unwrap()).unwrap();
    assert_eq!(manifest["api"]["edition"]["date"], "2028-02-29");
    assert_eq!(manifest["api"]["version"], "1.0");
}

#[test]
fn no_edition_is_inferred_from_versions_or_dates() {
    let source = SPEC
        .replace("x-api-edition:", "x-unrelated:")
        .replace("'1.0'", "'2028-02-29'");
    let api = lower(&source).unwrap();
    assert!(api.edition.is_none());
    let go = GoBackend {
        config: Default::default(),
    }
    .generate(&api)
    .unwrap();
    assert!(!go["core.go"].contains("Inbox-Edition"));
    assert!(!go["core.go"].contains("__API_EDITION__"));
}

#[test]
fn edition_needs_a_real_date_and_a_dedicated_header() {
    assert!(lower(&SPEC.replace("2028-02-29", "2027-02-29")).is_err());
    assert!(lower(&SPEC.replace("2028-02-29", "2028-02-29T00:00:00Z")).is_err());
    assert!(lower(&SPEC.replace("Inbox-Edition", "Authorization")).is_err());
    assert!(lower(&SPEC.replace("Inbox-Edition", "Inbox'bad-Edition")).is_err());
    assert!(lower(&SPEC.replace("Inbox-Edition", "Sec-Inbox-Edition")).is_err());
    let duplicate = format!(
        "{SPEC}
components:
  securitySchemes:
    key: {{type: apiKey, in: header, name: inbox-edition}}
security: [{{key: []}}]
"
    );
    assert!(lower(&duplicate)
        .unwrap_err()
        .to_string()
        .contains("x-api-edition.header"));
}
