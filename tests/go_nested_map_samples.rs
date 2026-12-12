//! A map nested inside a request struct must be sampled with its value type.
//! `map[string]any{}` does not compile against a `map[string]string` field,
//! which broke the generated Go test suite and Go doc samples.

use redwood::backends::Backend;

const SPEC: &str = r#"
openapi: 3.1.0
info:
  title: Shelf API
  version: '1.0'
servers:
  - url: https://api.shelf.example
paths:
  /v1/crates:
    post:
      tags: [CrateService]
      summary: Create a crate
      operationId: CrateService_CreateCrate
      requestBody:
        required: true
        content:
          application/json:
            schema:
              $ref: '#/components/schemas/CreateCrateRequest'
      responses:
        '200':
          description: OK
          content:
            application/json:
              schema:
                $ref: '#/components/schemas/Crate'
components:
  schemas:
    CreateCrateRequest:
      type: object
      required: [details]
      properties:
        details:
          $ref: '#/components/schemas/CrateDetails'
    CrateDetails:
      type: object
      required: [name, tags]
      properties:
        name:
          type: string
        tags:
          type: object
          additionalProperties:
            type: string
    Crate:
      type: object
      properties:
        id:
          type: string
"#;

#[test]
fn nested_string_map_samples_use_the_value_type() {
    let spec = redwood::openapi::parse(SPEC).expect("spec parses");
    let api = redwood::ir::lower::lower(&spec).expect("spec lowers");
    let files = redwood::backends::golang::GoBackend {
        config: Default::default(),
    }
    .generate(&api)
    .expect("go generates");

    let samples: Vec<&str> = files
        .iter()
        .filter(|(path, _)| path.ends_with("_test.go"))
        .map(|(_, contents)| contents.as_str())
        .filter(|contents| contents.contains("Tags:"))
        .collect();
    assert!(
        !samples.is_empty(),
        "a generated test samples the nested map"
    );
    for contents in samples {
        assert!(
            contents.contains("Tags: map[string]string{}"),
            "nested map is sampled as map[string]string"
        );
        assert!(
            !contents.contains("Tags: map[string]any{}"),
            "nested map is not sampled as map[string]any"
        );
    }
}
