use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const EXPECTED_NODE_IDS: &[&str] = &[
    "apollo.sfx.from_plan",
    "apollo.sfx.materialize",
    "apollo.sfx.select",
    "ares.plan.assemble_revision",
    "ares.revision.assemble_pair",
    "ares.revision.seal_generated_pair",
    "ares.script.assemble_revision",
    "ares.script.build",
    "ares.script.build_kit",
    "ares.script.critic_review",
    "ares.script.prepare_generation",
    "ares.visual.seal",
    "ares.voice.review",
    "artemis.evidence.seal",
    "artemis.references.snapshot",
    "athena.director.plan",
    "athena.visual.frame_plan",
    "athena.visual.from_ares_revision",
    "athena.visual.materialize_receipt",
    "athena.visual.plan",
    "athena.visual.safe_prompt",
    "atropos.ares.persist_plan_revision",
    "atropos.ares.persist_script_revision",
    "atropos.compose_and_render_v2",
    "atropos.draft",
    "atropos.typed_snapshot",
    "janus.intake.interpret",
    "janus.product.seal",
    "janus.proof.harvest",
    "janus.url.ingest",
    "karma.edge.refine",
    "karma.reconcile",
    "orpheus.audio.consume_sealed_voice",
    "orpheus.audio.materialize_receipt",
    "orpheus.audio.render_tts",
    "orpheus.audio.resolve_voice",
    "orpheus.audio.select_music",
    "orpheus.audio.synthesize_voice",
    "orpheus.audio.validate_sealed_clip",
    "orpheus.audio.validate_sealed_music_clip",
    "parzifal.identity.seal",
    "parzifal.references.snapshot",
    "parzifal.target.consolidate",
    "parzifal.target.generate",
    "parzifal.voice.seal",
];
const REQUIRED_FIELDS: &[&str] = &[
    "blocker",
    "contract_source",
    "entry_digest",
    "error",
    "input",
    "node_id",
    "observed_runtime_contract_digest",
    "output",
    "output_schema_digest",
    "owner",
    "registry_source",
    "side_effects",
    "source_revision",
    "status",
    "version",
];
const EXPECTED_REVISIONS: &[(&str, &str)] = &[
    ("apollo", "9a516a492e3b6e201d03dd129e590f7c055af162"),
    ("ares", "173df263a8a5100f05adef421471033465e1ee71"),
    ("artemis", "4bf754e326fe9f9590a419c53f1552064287ee19"),
    ("athena", "612f7a2f585f5dcd086aaf8e435e2cada3933cdc"),
    ("atropos", "a7dd805d20be9129bcc4cd152ab369d9112ae96d"),
    ("janus", "73d16f79f9dd24972fcbe350f8dbba013826d96b"),
    ("karma", "bc5561de963bd5db9bf8eff860980ed94e38b1ba"),
    ("orpheus", "4f453de621f2c865b3ab2549056f1e8aa2581ffe"),
    ("parzifal", "21c8cdac5fb5627d189c97ddf806532742868293"),
];
fn valid_digest(value: &Value) -> bool {
    value
        .as_str()
        .and_then(|s| s.strip_prefix("sha256:"))
        .is_some_and(|s| {
            s.len() == 64
                && s.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
}
fn sha(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}
#[test]
fn manifest_binds_every_pinned_node_and_failure_reason() {
    let manifest: Value = serde_json::from_str(include_str!(
        "../../hiob_contracts/runtime_node_manifest.json"
    ))
    .unwrap();
    let nodes = manifest["nodes"].as_array().unwrap();
    assert_eq!(manifest["manifest_version"], "runtime-node-contracts.v1");
    assert_eq!(manifest["node_count"], 45);
    assert_eq!(nodes.len(), 45);
    let ids: BTreeSet<_> = nodes
        .iter()
        .map(|n| n["node_id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, EXPECTED_NODE_IDS.iter().copied().collect());
    let revisions: BTreeMap<_, _> = EXPECTED_REVISIONS.iter().copied().collect();
    let mut blockers = BTreeMap::new();
    let mut active = 0;
    for n in nodes {
        let owner = n["owner"].as_str().unwrap();
        let id = n["node_id"].as_str().unwrap();
        assert_eq!(id.split('.').next(), Some(owner));
        assert_eq!(n["source_revision"], revisions[owner]);
        let mut descriptor = n.as_object().unwrap().clone();
        assert_eq!(
            descriptor
                .keys()
                .map(String::as_str)
                .collect::<BTreeSet<_>>(),
            REQUIRED_FIELDS.iter().copied().collect()
        );
        let digest = descriptor.remove("entry_digest").unwrap();
        assert_eq!(digest, sha(&serde_json::to_vec(&descriptor).unwrap()));
        let registry = if id == "artemis.references.snapshot" {
            "app"
        } else {
            "registry"
        };
        assert_eq!(
            n["registry_source"],
            format!("hiob_{owner}/node_server/{registry}.py")
        );
        let src = n["contract_source"].as_str().unwrap();
        assert!(src.starts_with(&format!("hiob_{owner}/node_server/")) && src.ends_with(".py"));
        for key in ["input", "error", "version"] {
            assert!(n[key].as_str().is_some_and(|s| !s.is_empty()));
        }
        let effects = n["side_effects"].as_array().unwrap();
        assert_eq!(
            effects
                .iter()
                .map(|e| e.as_str().unwrap())
                .collect::<BTreeSet<_>>()
                .len(),
            effects.len()
        );
        if n["status"] == "active" {
            active += 1;
            assert!(n["output"]
                .as_str()
                .is_some_and(|s| !s.is_empty() && s != "UnspecifiedInternalOutput"));
            assert!(valid_digest(&n["output_schema_digest"]));
            assert_ne!(
                n["output_schema_digest"],
                format!("sha256:{}", "0".repeat(64))
            );
            assert_eq!(
                n["output_schema_digest"],
                n["observed_runtime_contract_digest"]
            );
            assert!(n["blocker"].is_null());
            continue;
        }
        assert_eq!(n["status"], "blocked");
        assert!(n["output_schema_digest"].is_null());
        let blocker = n["blocker"].as_str().unwrap();
        *blockers.entry(blocker).or_insert(0) += 1;
        match blocker {
            "MISSING_TYPED_OUTPUT_CONTRACT" => assert!(n["output"].is_null()),
            "MISSING_OUTPUT_SCHEMA_DIGEST" => assert!(n["output"]
                .as_str()
                .is_some_and(|s| !s.is_empty() && s != "UnspecifiedInternalOutput")),
            _ => {
                assert!(n["output"].as_str().is_some_and(|s| !s.is_empty()));
                assert!(valid_digest(&n["observed_runtime_contract_digest"]));
            }
        }
    }
    assert_eq!(active, 1);
    assert_eq!(
        blockers,
        BTreeMap::from([
            ("MISSING_TYPED_OUTPUT_CONTRACT", 32),
            ("MISSING_OUTPUT_SCHEMA_DIGEST", 8),
            ("PARTIAL_OUTPUT_SCHEMA_DIGEST", 1),
            ("OUTPUT_EXTENDS_DECLARED_CONTRACT", 1),
            ("MISSING_CANONICAL_OUTPUT_VALIDATOR", 1),
            ("OUTPUT_WRAPS_DECLARED_CONTRACT", 1)
        ])
    );
}
#[test]
fn parzifal_contracts_bind_the_recorded_source_excerpts() {
    let truth: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/parzifal_node_contract_truth_21c8cdac.json"
    ))
    .unwrap();
    let manifest: Value = serde_json::from_str(include_str!(
        "../../hiob_contracts/runtime_node_manifest.json"
    ))
    .unwrap();
    let provenance = &truth["provenance"];
    assert_eq!(
        provenance["extraction_method"],
        "git show <source_revision>:<source_path> | sed -n '<line_spec>'"
    );
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/fixtures");
    for s in provenance["sources"].as_array().unwrap() {
        assert!(valid_digest(&s["source_file_sha256"]));
        assert_eq!(
            s["excerpt_sha256"],
            sha(&std::fs::read(dir.join(s["excerpt_path"].as_str().unwrap())).unwrap())
        );
    }
    for (id, expected) in truth["nodes"].as_object().unwrap() {
        let actual = manifest["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|n| n["node_id"] == id.as_str())
            .unwrap();
        assert_eq!(actual["source_revision"], truth["source_revision"]);
        assert_eq!(
            actual["registry_source"],
            "hiob_parzifal/node_server/registry.py"
        );
        assert_eq!(actual["contract_source"], truth["contract_source"]);
        for key in [
            "output",
            "output_schema_digest",
            "observed_runtime_contract_digest",
            "status",
            "blocker",
        ] {
            assert_eq!(actual[key], expected[key], "{id}.{key}");
        }
    }
}
