use hiob_contracts_wire::{canonical_json, sha256_digest, NonFiniteNumber};
use serde_json::{Number, Value};
use sha2::{Digest, Sha256};

#[test]
fn original_json_and_planet_output_signatures() {
    let vectors: Vec<Value> = serde_json::from_str(include_str!("vectors.json")).unwrap();
    for v in vectors {
        let input = v["input"].as_str().unwrap();
        let parsed: Value = serde_json::from_str(input).unwrap();
        assert_eq!(
            canonical_json(&parsed).unwrap(),
            v["canonical"].as_str().unwrap(),
            "{input}"
        );
        assert_eq!(
            sha256_digest(&parsed).unwrap(),
            v["digest"].as_str().unwrap(),
            "{input}"
        );
    }
}

#[test]
fn finite_binary64_spelling_matches_the_frozen_sdk_oracle() {
    // Hash a newline-delimited stream of CPython's canonical JSON for exactly
    // the same f64 bit patterns, independent of number formatting in this crate.
    let mut state = 0x243f6a8885a308d3u64;
    let mut digester = Sha256::new();
    let mut checked = 0;
    for _ in 0..65536 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let v = f64::from_bits(state);
        if let Some(n) = Number::from_f64(v) {
            digester.update(canonical_json(&Value::Number(n)).unwrap().as_bytes());
            digester.update(b"\n");
            checked += 1;
        }
    }
    assert_eq!(checked, 65496);
    assert_eq!(
        format!("{:x}", digester.finalize()),
        "6fcb72e0e77ca5c625acccd37df18eb7d274a1e1885e241591b1674b43bd56e4"
    );
}

#[test]
fn overflowing_binary64_does_not_sign_nonfinite_values() {
    for raw in ["1e9999", "-1e9999"] {
        let value = serde_json::from_str::<Value>(raw).unwrap();
        assert_eq!(canonical_json(&value), Err(NonFiniteNumber));
        assert_eq!(sha256_digest(&value), Err(NonFiniteNumber));
    }
}
