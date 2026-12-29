// Copyright 2026 Oxide Computer Company

use progenitor_impl::{GenerationSettings, Generator};
use serde_json::json;

fn fixture() -> openapiv3::OpenAPI {
    let response = |name: &str| {
        json!({"description":"ok","content":{"application/json":{
        "schema":{"$ref":format!("#/components/schemas/{name}")}}}})
    };
    serde_json::from_value(json!({
        "openapi":"3.0.3","info":{"title":"SDK fixture","version":"1"},
        "paths":{
            "/register":{"post":{"operationId":"register","parameters":[
                {"in":"header","name":"Authorization","required":true,"schema":{"type":"string"}},
                {"in":"header","name":"X-JWT-Token","schema":{"type":"string"}}],
                "responses":{"201":response("Receipt"),"200":response("Receipt")}}},
            "/status":{"get":{"operationId":"status","responses":{"200":response("Public")}}}
        },"components":{"schemas":{
            "Receipt":{"type":"object","required":["ref"],"properties":{"ref":{"$ref":"#/components/schemas/Secret"}}},
            "Secret":{"type":"string","x-sensitive":true},"Public":{"type":"string"}
        }}
    })).unwrap()
}

#[test]
fn redact_only_sensitive_successes_and_handle_both_explicit_codes() {
    for enabled in [false, true] {
        let code = Generator::new(
            GenerationSettings::default()
                .with_redact_sensitive_debug(enabled)
                .with_non_exhaustive(enabled)
                .with_injectable_hooks(enabled),
        )
        .generate_tokens(&fixture())
        .unwrap()
        .to_string();
        let register = code
            .split("pub async fn register")
            .nth(1)
            .unwrap()
            .split("pub async fn status")
            .next()
            .unwrap();
        for code in ["200u16", "201u16"] {
            assert!(register.contains(code));
        }
        assert_eq!(
            register.matches("invalid sensitive response").count(),
            if enabled { 2 } else { 0 }
        );
        assert!(
            !code
                .split("pub async fn status")
                .nth(1)
                .unwrap()
                .contains("invalid sensitive response")
        );
        assert_eq!(
            register.matches("set_sensitive").count(),
            if enabled { 2 } else { 0 }
        );
        for needle in [
            "Receipt(<redacted>)",
            "Secret(<redacted>)",
            "non_exhaustive",
            "pub mod builder",
            "trait CoreRequestExecutor",
            "trait CoreHooks",
            "fn new_with_client_hooks_and_executor",
            "fn execute_request",
        ] {
            assert_eq!(code.contains(needle), enabled, "{needle}");
        }
    }
}

#[test]
fn a_sensitive_success_protects_all_success_decoders_for_the_operation() {
    let response = |marked: bool| json!({"description":"payload", "content":{"application/json":{"schema":{"type":"string","x-sensitive":marked}}}});
    let api = serde_json::from_value(json!({"openapi":"3.0.3", "info":{"title":"status","version":"1"}, "paths":{
        "/state":{"get":{"operationId":"state","responses":{"200":response(false),"201":response(true),"400":response(false)}}}
    }})).unwrap();
    let code = Generator::new(GenerationSettings::default().with_redact_sensitive_debug(true))
        .generate_tokens(&api)
        .unwrap()
        .to_string();
    assert_eq!(code.matches("invalid sensitive response").count(), 2);
}
