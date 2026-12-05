use crate::typed_fields::{field_method, imports, model_with_validators, schema, FieldMethod};
use pyo3::{
    exceptions::PyValueError,
    prelude::*,
    types::{PyDict, PyFrozenSet, PyList, PySet, PyString, PyTuple},
};
type Obj<'p> = Bound<'p, PyAny>;
const REVISION: &str = "hiob_contracts.ares_script_revision_v1";
const PAIRS: [(&str, &str); 5] = [
    ("janus", "product_truth"),
    ("karma", "story_brief"),
    ("parzifal", "identity_lock"),
    ("artemis", "evidence_bundle"),
    ("metis", "hook_directive"),
];
const ACCEPTED: [&str; 5] = [
    "authority_ref",
    "sealed_payload",
    "issuer",
    "status",
    "upstream_output_digests",
];
const RAW13: [&str; 4] = ["13q", "raw13q", "intake13q", "thirteenquestions"];
const TRUST: [&str; 3] = ["verified", "isverified", "trustedrunoutputdigest"];
const SHORTCUTS: [&str; 4] = ["beats", "nbeats", "beatcount", "storybeats"];
fn check(ok: bool, msg: impl Into<String>) -> PyResult<()> {
    if ok {
        Ok(())
    } else {
        Err(PyValueError::new_err(msg.into()))
    }
}
#[pyfunction]
fn _normalized_key(value: &Obj<'_>) -> PyResult<String> {
    Ok(value
        .call_method0("lower")?
        .extract::<String>()?
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect())
}
#[pyfunction(signature=(value,*,path,allow_story_brief))]
fn _reject_unsealed_mapping_keys(
    value: &Obj<'_>,
    path: &str,
    allow_story_brief: bool,
) -> PyResult<()> {
    for pair in value.call_method0("items")?.try_iter()? {
        let pair = pair?;
        let key = pair.get_item(0)?.str()?;
        let norm = _normalized_key(key.as_any())?;
        check(
            !RAW13.contains(&norm.as_str()),
            "raw 13Q is forbidden in a producer seal",
        )?;
        check(
            !TRUST.contains(&norm.as_str()),
            "caller-provided verified/trusted flags are forbidden in a producer seal",
        )?;
        check(
            allow_story_brief || !SHORTCUTS.contains(&norm.as_str()),
            "raw story beat/count shortcut is forbidden outside Karma story_brief",
        )?;
        _reject_unsealed_payload_keys(
            &pair.get_item(1)?,
            &format!("{path}.{key}"),
            allow_story_brief,
        )?;
    }
    Ok(())
}
#[pyfunction(signature=(value,*,path,allow_story_brief))]
fn _reject_unsealed_sequence_keys(
    value: &Obj<'_>,
    path: &str,
    allow_story_brief: bool,
) -> PyResult<()> {
    for (idx, v) in value.try_iter()?.enumerate() {
        _reject_unsealed_payload_keys(&v?, &format!("{path}[{idx}]"), allow_story_brief)?;
    }
    Ok(())
}
#[pyfunction(signature=(value,*,path,allow_story_brief))]
fn _reject_unsealed_payload_keys(
    value: &Obj<'_>,
    path: &str,
    allow_story_brief: bool,
) -> PyResult<()> {
    if value.is_instance(&value.py().import("collections.abc")?.getattr("Mapping")?)? {
        _reject_unsealed_mapping_keys(value, path, allow_story_brief)?;
    } else if value.is_instance_of::<PyTuple>() || value.is_instance_of::<PyList>() {
        _reject_unsealed_sequence_keys(value, path, allow_story_brief)?;
    }
    Ok(())
}
#[pyfunction]
fn story_producer_artifact_pair_v4(
    producer: &str,
    artifact_type: &str,
) -> PyResult<(String, String)> {
    check(
        PAIRS.contains(&(producer, artifact_type)),
        "producer/artifact_type is not an allowed V4 seal pair",
    )?;
    Ok((producer.into(), artifact_type.into()))
}
fn json_value<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    value
        .py()
        .import(REVISION)?
        .call_method1("_json_value", (value,))
}
#[pyfunction]
fn canonical_story_producer_payload_digest_v4<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    value
        .py()
        .import(REVISION)?
        .call_method1("_validate_json", (value, "canonical_payload"))?;
    value
        .py()
        .import("hiob_contracts.factory")?
        .call_method1("sha256_digest", (json_value(value)?,))
}
fn digest_excluding<'p>(v: &Obj<'p>, key: &str) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(v.py());
    kw.set_item("exclude", PySet::new(v.py(), [key])?)?;
    v.py()
        .import(REVISION)?
        .call_method("canonical_contract_digest_v1", (v,), Some(&kw))
}
#[pyfunction]
fn story_producer_seal_payload_digest_v4<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    digest_excluding(value, "payload_digest")
}
#[pyfunction]
fn story_producer_staged_ref_digest_v4<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    digest_excluding(value, "candidate_digest")
}
#[pyfunction]
fn story_producer_accepted_authority_projection_v4_schema_descriptor(
    py: Python<'_>,
) -> PyResult<Bound<'_, PyDict>> {
    let out = PyDict::new(py);
    for (k, v) in [
        ("owner", "star_db_rpc"),
        ("accepted_authority", "external_only"),
        ("issuer", "<producer>.authority"),
        ("status", "accepted"),
        ("consumer", "ares_strict_request_parser"),
    ] {
        out.set_item(k, v)?;
    }
    out.set_item("fields", ACCEPTED.to_vec())?;
    Ok(out)
}
#[pyfunction(signature=(*,producer,upstream_output_digests))]
fn _require_staged_upstream_lineage(
    producer: &str,
    upstream_output_digests: &Obj<'_>,
) -> PyResult<()> {
    let n = upstream_output_digests.len()?;
    match producer {
        "janus" => check(
            n == 0,
            "Janus staged candidate must be the root with no upstream digest",
        ),
        "karma" => check(
            n == 1,
            "Karma staged candidate must name exactly one Janus output",
        ),
        "parzifal" => check(
            n == 1,
            "Parzifal staged candidate must name exactly one Karma output",
        ),
        "artemis" => check(
            n == 0,
            "Artemis staged candidate must leave trusted-run lineage to Star DB",
        ),
        "metis" => check(
            n == 0,
            "Metis staged candidate must leave trusted-run lineage to Star DB",
        ),
        _ => Ok(()),
    }
}
#[pyfunction(signature=(*,producer,artifact_type,artifact_digest,canonical_payload))]
fn _validate_artifact_payload(
    producer: &str,
    artifact_type: &str,
    artifact_digest: &Obj<'_>,
    canonical_payload: &Obj<'_>,
) -> PyResult<()> {
    let value = json_value(canonical_payload)?;
    let pair = (producer, artifact_type);
    _reject_unsealed_payload_keys(
        &value,
        "canonical_payload",
        pair == ("karma", "story_brief"),
    )?;
    let (class, field, msg) = match pair {
        ("karma", "story_brief") => (
            "AresStoryNarrativeBriefV4",
            "story_brief_digest",
            "artifact_digest must equal Karma story_brief_digest",
        ),
        ("artemis", "evidence_bundle") => (
            "AresStoryEvidenceBundleV4",
            "evidence_bundle_digest",
            "artifact_digest must equal Artemis evidence_bundle_digest",
        ),
        ("metis", "hook_directive") => (
            "AresStoryHookDirectiveV4",
            "directive_digest",
            "artifact_digest must equal Metis directive_digest",
        ),
        _ => return Ok(()),
    };
    let typed = value
        .py()
        .import("hiob_contracts.ares_create_story_v4")?
        .getattr(class)?
        .call_method1("model_validate", (&value,))?;
    check(artifact_digest.eq(typed.getattr(field)?)?, msg)
}
#[pyfunction]
fn tuple_lineage<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    if value.is_instance_of::<PyList>() {
        value.py().get_type::<PyTuple>().call1((value,))
    } else {
        Ok(value.clone())
    }
}
#[pyfunction]
fn freeze<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(value.is_truthy()?, "canonical_payload must not be empty")?;
    let revision = value.py().import(REVISION)?;
    revision.call_method1("_validate_json", (value, "canonical_payload"))?;
    let version = value.call_method1("get", ("contract_version",))?;
    check(
        version.is_instance_of::<PyString>() && version.call_method0("strip")?.is_truthy()?,
        "canonical_payload must declare a nonblank contract_version",
    )?;
    revision.call_method1("_deep_freeze_json", (value,))
}
#[pyfunction]
fn serialize<'p>(_obj: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    json_value(value)
}
fn stage(obj: &Obj<'_>, reference: bool) -> PyResult<(String, String)> {
    let producer: String = obj.getattr("producer")?.extract()?;
    let kind: String = obj.getattr("artifact_type")?.extract()?;
    story_producer_artifact_pair_v4(&producer, &kind)?;
    if reference {
        check(
            obj.getattr("issuer")?.eq(&producer)?,
            "issuer must equal the producer that owns this staged pair",
        )?;
    }
    let lineage = obj.getattr("upstream_output_digests")?;
    _require_staged_upstream_lineage(&producer, &lineage)?;
    check(
        !lineage.contains(obj.getattr("source_output_digest")?)?,
        "source_output_digest must not appear in upstream lineage",
    )?;
    Ok((producer, kind))
}
#[pyfunction]
fn bind_payload<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let (producer, kind) = stage(obj, false)?;
    let raw = obj.getattr("canonical_payload")?;
    check(
        obj.getattr("canonical_payload_digest")?
            .eq(canonical_story_producer_payload_digest_v4(&raw)?)?,
        "canonical_payload_digest must bind the canonical producer payload",
    )?;
    check(
        obj.getattr("payload_digest")?
            .eq(story_producer_seal_payload_digest_v4(obj)?)?,
        "payload_digest must bind the canonical producer seal payload",
    )?;
    _validate_artifact_payload(&producer, &kind, &obj.getattr("artifact_digest")?, &raw)?;
    Ok(obj.clone())
}
#[pyfunction]
fn bind_reference<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    stage(obj, true)?;
    check(
        obj.getattr("candidate_digest")?
            .eq(story_producer_staged_ref_digest_v4(obj)?)?,
        "candidate_digest must bind the canonical staged reference",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn bind_candidate<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let payload = obj.getattr("payload")?;
    let reference = obj.getattr("staged_ref")?;
    check(
        payload.getattr("scope")?.eq(reference.getattr("scope")?)?,
        "payload and staged_ref must share the exact seal scope",
    )?;
    for f in [
        "producer",
        "artifact_type",
        "artifact_digest",
        "source_output_digest",
        "upstream_output_digests",
        "canonical_payload_digest",
        "payload_digest",
    ] {
        check(
            payload.getattr(f)?.eq(reference.getattr(f)?)?,
            format!("staged_ref.{f} must match the immutable seal payload"),
        )?;
    }
    Ok(obj.clone())
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    m.add("re", py.import("re")?)?;
    imports(m, "typing", &["Any", "Literal"])?;
    imports(m, "collections.abc", &["Mapping"])?;
    imports(
        m,
        "pydantic",
        &[
            "BaseModel",
            "field_serializer",
            "field_validator",
            "model_validator",
        ],
    )?;
    imports(
        m,
        "hiob_contracts.ares_create_story_v4",
        &[
            "AresStoryEvidenceBundleV4",
            "AresStoryHookDirectiveV4",
            "AresStoryNarrativeBriefV4",
        ],
    )?;
    imports(
        m,
        REVISION,
        &[
            "DigestStr",
            "NonBlankStr",
            "_FROZEN_STRICT",
            "_deep_freeze_json",
            "_json_value",
            "_validate_json",
            "canonical_contract_digest_v1",
        ],
    )?;
    imports(m, "hiob_contracts.factory", &["sha256_digest"])?;
    m.add("STORY_PRODUCER_ARTIFACT_PAIRS_V4", PyTuple::new(py, PAIRS)?)?;
    m.add(
        "_STORY_PRODUCER_ARTIFACT_PAIR_SET_V4",
        PyFrozenSet::new(py, PAIRS)?,
    )?;
    m.add(
        "STORY_PRODUCER_ACCEPTED_AUTHORITY_FIELD_NAMES_V4",
        PyTuple::new(py, ACCEPTED)?,
    )?;
    for (name, keys) in [
        ("_FORBIDDEN_RAW_13Q_KEYS", &RAW13[..]),
        ("_FORBIDDEN_TRUST_KEYS", &TRUST[..]),
        ("_RAW_STORY_SHORTCUT_KEYS", &SHORTCUTS[..]),
    ] {
        m.add(name, PyFrozenSet::new(py, keys)?)?;
    }
    macro_rules! export {($($f:ident),*)=>{$(m.add_function(wrap_pyfunction!($f,m)?)?;)*};}
    export!(
        _normalized_key,
        _reject_unsealed_mapping_keys,
        _reject_unsealed_sequence_keys,
        _reject_unsealed_payload_keys,
        _require_staged_upstream_lineage,
        _validate_artifact_payload,
        story_producer_artifact_pair_v4,
        canonical_story_producer_payload_digest_v4,
        story_producer_seal_payload_digest_v4,
        story_producer_staged_ref_digest_v4,
        story_producer_accepted_authority_projection_v4_schema_descriptor
    );
    let raw = include_str!("schema/story_producer_seal_v4.json");
    let specs = schema(m, raw)?;
    for (name, after) in [
        ("StoryProducerSealScopeV4", None),
        (
            "StoryProducerSealPayloadV4",
            Some((
                "_bind_canonical_payload_and_lineage",
                wrap_pyfunction!(bind_payload, m)?,
            )),
        ),
        (
            "StoryProducerStagedRefV4",
            Some((
                "_bind_staging_identity_and_lineage",
                wrap_pyfunction!(bind_reference, m)?,
            )),
        ),
        (
            "StoryProducerSealCandidateV4",
            Some((
                "_bind_payload_to_staged_ref",
                wrap_pyfunction!(bind_candidate, m)?,
            )),
        ),
    ] {
        let validators = PyDict::new(py);
        if matches!(
            name,
            "StoryProducerSealPayloadV4" | "StoryProducerStagedRefV4"
        ) {
            field_method(
                m,
                name,
                &validators,
                "_upstream_to_tuple",
                &["upstream_output_digests"],
                FieldMethod::Validate("before"),
                wrap_pyfunction!(tuple_lineage, m)?,
            )?;
        }
        if name == "StoryProducerSealPayloadV4" {
            field_method(
                m,
                name,
                &validators,
                "_freeze_canonical_payload",
                &["canonical_payload"],
                FieldMethod::Validate("after"),
                wrap_pyfunction!(freeze, m)?,
            )?;
            field_method(
                m,
                name,
                &validators,
                "_serialize_canonical_payload",
                &["canonical_payload"],
                FieldMethod::Serialize,
                wrap_pyfunction!(serialize, m)?,
            )?;
        }
        model_with_validators(m, &specs, name, after, &validators)?;
    }
    crate::typed_fields::finish_exports(m, raw)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn five_producers_stage_material_and_star_retains_accepted_authority() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import("hiob_contracts.story_producer_seal_v4")?;
            let root = py.import("hiob_contracts")?;
            for name in [
                "story_producer_seal_to_ares_authority_ref_v4",
                "StoryProducerSealLedgerRecordV4",
                "StoryProducerAcceptedAuthorityProjectionV4",
            ] {
                assert!(!root.hasattr(name)?);
            }
            let cls = m.getattr("StoryProducerSealCandidateV4")?;
            let golden = py.import("json")?.call_method1(
                "loads",
                (include_str!("../tests/native/producer-staging.json"),),
            )?;
            let roots = golden.get_item("roots")?;
            let descriptor = m.call_method0(
                "story_producer_accepted_authority_projection_v4_schema_descriptor",
            )?;
            for (key, value) in [
                ("owner", "star_db_rpc"),
                ("accepted_authority", "external_only"),
                ("issuer", "<producer>.authority"),
                ("status", "accepted"),
                ("consumer", "ares_strict_request_parser"),
            ] {
                assert!(descriptor.get_item(key)?.eq(value)?);
            }
            assert_eq!(
                descriptor.get_item("fields")?.extract::<Vec<String>>()?,
                ACCEPTED
            );
            let copy = py.import("copy")?;
            for case in golden.get_item("cases")?.try_iter()? {
                let case = case?;
                let producer = case.get_item("producer")?;
                let value = copy.call_method1("deepcopy", (roots.get_item(&producer)?,))?;
                for edit in case.get_item("edits")?.try_iter()? {
                    let edit = edit?;
                    let path = edit.get_item(0)?;
                    let mut dest = value.clone();
                    for i in 0..path.len()? - 1 {
                        dest = dest.get_item(path.get_item(i)?)?;
                    }
                    dest.set_item(path.get_item(path.len()? - 1)?, edit.get_item(1)?)?;
                }
                let expected = case.get_item("messages")?;
                let result = cls.call_method1("model_validate", (&value,));
                if expected.is_truthy()? {
                    let errors = result.unwrap_err().value(py).call_method0("errors")?;
                    assert_eq!(errors.len()?, expected.len()?);
                    for i in 0..errors.len()? {
                        assert!(errors
                            .get_item(i)?
                            .get_item("msg")?
                            .eq(expected.get_item(i)?)?);
                    }
                } else {
                    let candidate = result?;
                    let payload = candidate.getattr("payload")?;
                    let reference = candidate.getattr("staged_ref")?;
                    assert!(reference.getattr("issuer")?.eq(&producer)?);
                    assert!(reference.getattr("status")?.eq("sealed")?);
                    assert!(reference.setattr("status", "accepted").is_err());
                    assert!(payload
                        .getattr("canonical_payload")?
                        .set_item("tampered", true)
                        .is_err());
                    let kw = PyDict::new(py);
                    kw.set_item("mode", "json")?;
                    assert!(candidate
                        .call_method("model_dump", (), Some(&kw))?
                        .eq(value)?);
                }
            }
            let candidate = cls.call_method1("model_validate", (roots.get_item("janus")?,))?;
            let payload = candidate.getattr("payload")?;
            let staged = candidate.getattr("staged_ref")?;
            let fresh = |obj: &Obj<'_>, field: &str, value: &Obj<'_>| -> PyResult<Py<PyAny>> {
                let kw = PyDict::new(py);
                let patch = PyDict::new(py);
                patch.set_item(field, value)?;
                kw.set_item("update", patch)?;
                Ok(obj.call_method("model_copy", (), Some(&kw))?.unbind())
            };
            let wrong = PyString::new(py, &format!("sha256:{}", "0".repeat(64)));
            for (obj, field, method) in [
                (
                    &payload,
                    "canonical_payload_digest",
                    "_bind_canonical_payload_and_lineage",
                ),
                (
                    &payload,
                    "payload_digest",
                    "_bind_canonical_payload_and_lineage",
                ),
                (
                    &staged,
                    "candidate_digest",
                    "_bind_staging_identity_and_lineage",
                ),
            ] {
                assert!(fresh(obj, field, wrong.as_any())?
                    .bind(py)
                    .call_method0(method)
                    .unwrap_err()
                    .to_string()
                    .contains(field));
            }
            let scope = fresh(
                &staged.getattr("scope")?,
                "run_id",
                PyString::new(py, "other").as_any(),
            )?;
            for (field, value, error) in [
                ("scope", scope.bind(py), "exact seal scope"),
                (
                    "artifact_digest",
                    wrong.as_any(),
                    "staged_ref.artifact_digest",
                ),
            ] {
                let reference = fresh(&staged, field, value)?;
                assert!(fresh(&candidate, "staged_ref", reference.bind(py))?
                    .bind(py)
                    .call_method0("_bind_payload_to_staged_ref")
                    .unwrap_err()
                    .to_string()
                    .contains(error));
            }
            let invalid = PyDict::new(py);
            for msg in ["must not be empty", "nonblank contract_version"] {
                assert!(payload
                    .get_type()
                    .call_method1("_freeze_canonical_payload", (&invalid,))
                    .unwrap_err()
                    .to_string()
                    .contains(msg));
                invalid.set_item("contract_version", " ")?;
            }
            Ok(())
        })
        .unwrap()
    }
}
