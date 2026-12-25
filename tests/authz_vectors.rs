//! 認可判定の試験ベクタ (`tests/vectors/authz-shared.json`) との照合。
//! ベクタは TORO-Auth の spec/authz (Lean の仕様) が作る。TORO-Auth の docs/authz-spec.md を参照。

use serde_json::Value;
use toro_api::identity::Session;

#[test]
fn can_write_matches_the_spec() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/vectors/authz-shared.json"
    );
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let cases = v["authz"].as_array().unwrap();
    assert!(cases.len() > 100);
    for case in cases {
        let session = Session {
            claims: case["claims"].as_object().unwrap().clone(),
        };
        assert_eq!(
            session.can_write(),
            case["expect"]["can_write"].as_bool().unwrap(),
            "{}",
            case["claims"]
        );
    }
}
