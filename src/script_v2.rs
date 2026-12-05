use crate::typed_fields::{field_method, imports, model_with_validators, schema, FieldMethod};
use pyo3::{
    exceptions::PyValueError,
    prelude::*,
    types::{PyDict, PyList, PySet, PyTuple},
};
use std::collections::HashSet;
type Obj<'p> = Bound<'p, PyAny>;
const MOD: &str = "hiob_contracts.ares_create_script_v2";
const REV: &str = "hiob_contracts.ares_script_revision_v1";
fn check(ok: bool, msg: impl Into<String>) -> PyResult<()> {
    if ok {
        Ok(())
    } else {
        Err(PyValueError::new_err(msg.into()))
    }
}
fn seals(obj: &Obj<'_>, field: &str, msg: &str) -> PyResult<()> {
    let kw = PyDict::new(obj.py());
    kw.set_item("exclude", PySet::new(obj.py(), [field])?)?;
    check(
        obj.getattr(field)?.eq(obj.py().import(REV)?.call_method(
            "canonical_contract_digest_v1",
            (obj,),
            Some(&kw),
        )?)?,
        msg,
    )
}
#[pyfunction]
fn request_content_digest<'p>(request: &Obj<'p>) -> PyResult<Obj<'p>> {
    request
        .py()
        .import(REV)?
        .call_method1("canonical_contract_digest_v1", (request,))
}
#[pyfunction]
fn accepted<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let receipt = obj.getattr("accepted_p2a_receipt")?;
    check(
        receipt.getattr("edge_id")?.eq("p2a")?,
        "accepted_p2a_receipt.edge_id must be 'p2a'",
    )?;
    let decision = receipt.getattr("decision")?;
    check(
        decision.eq("accepted")?,
        format!(
            "accepted_p2a_receipt.decision must be 'accepted' (got {})",
            decision.repr()?
        ),
    )?;
    check(
        receipt
            .getattr("target_contract")?
            .getattr("name")?
            .eq("AresScriptInput")?,
        "accepted_p2a_receipt.target_contract.name must be 'AresScriptInput'",
    )?;
    check(
        receipt
            .getattr("source_output_digests")?
            .contains(obj.getattr("identity_lock_digest")?)?,
        "identity_lock_digest must appear in accepted_p2a_receipt.source_output_digests",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn speaker<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(obj.py());
    for k in [
        "subject_id",
        "face_id",
        "voice_id",
        "identity_binding_digest",
    ] {
        kw.set_item(k, obj.getattr(k)?)?;
    }
    let errors = obj
        .py()
        .import("hiob_contracts.character_identity_v1")?
        .call_method("character_identity_binding_errors_v1", (), Some(&kw))?;
    if errors.is_truthy()? {
        return Err(PyValueError::new_err(
            errors.get_item(0)?.extract::<String>()?,
        ));
    }
    Ok(obj.clone())
}
#[pyfunction]
fn roles<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let speakers = obj.getattr("speakers")?;
    let mut seen = HashSet::<String>::new();
    for slot in speakers.try_iter()? {
        check(
            seen.insert(slot?.getattr("role")?.extract()?),
            "speakers roles must be unique",
        )?;
    }
    let voice = obj.getattr("voice_spec")?;
    if !voice.is_none() {
        check(
            speakers.len()? == 1,
            "voice_spec requires exactly one sealed speaker",
        )?;
        check(
            voice
                .getattr("subject_id")?
                .eq(speakers.get_item(0)?.getattr("subject_id")?)?,
            "voice_spec.subject_id must match the sealed speaker",
        )?;
    }
    Ok(obj.clone())
}
#[pyfunction]
fn to_tuple<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    if value.is_instance_of::<PyList>() {
        value.py().get_type::<PyTuple>().call1((value,))
    } else {
        Ok(value.clone())
    }
}
fn freeze<'p>(value: &Obj<'p>, name: &str) -> PyResult<Obj<'p>> {
    let rev = value.py().import(REV)?;
    rev.call_method1("_validate_json", (value, name))?;
    rev.call_method1("_deep_freeze_json", (value,))
}
#[pyfunction]
fn facts<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    freeze(value, "facts_block")
}
#[pyfunction]
fn master<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(value.is_truthy()?, "master_sales_script must not be empty")?;
    freeze(value, "master_sales_script")
}
#[pyfunction]
fn pronunciation<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    value.py().import(REV)?.call_method1(
        "_FrozenMapping",
        (value.py().get_type::<PyDict>().call1((value,))?,),
    )
}
#[pyfunction]
fn serialize<'p>(_obj: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    value
        .py()
        .import(REV)?
        .call_method1("_json_value", (value,))
}
#[pyfunction]
fn claims<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let allowed = obj.getattr("allowed_claim_ids")?;
    let mut seen = HashSet::<String>::new();
    let unknown = PyList::empty(obj.py());
    for c in obj.getattr("claims")?.try_iter()? {
        let id = c?.getattr("claim_id")?;
        check(
            seen.insert(id.extract()?),
            "claims claim_id values must be unique",
        )?;
        if allowed.is_truthy()? && !allowed.contains(&id)? && unknown.len() < 5 {
            unknown.append(id)?;
        }
    }
    check(
        unknown.is_empty(),
        format!("claims not in allowed_claim_ids: {unknown}"),
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn request<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let auth = obj.getattr("authority")?;
    for (section, field) in [
        ("identity", "identity_lock_digest"),
        ("product_facts", "product_truth_digest"),
    ] {
        check(
            obj.getattr(section)?
                .getattr(field)?
                .eq(auth.getattr(field)?)?,
            format!("{section}.{field} must equal authority.{field}"),
        )?;
    }
    Ok(obj.clone())
}
fn ordered(segments: &Obj<'_>, message: &str) -> PyResult<()> {
    for (i, v) in segments.try_iter()?.enumerate() {
        check(v?.getattr("beat_index")?.eq(i)?, message)?;
    }
    Ok(())
}
#[pyfunction]
fn package<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let voice = obj.getattr("voice_script")?;
    let cap = obj.getattr("caption_script")?;
    check(
        voice.len()? > 0,
        "voice_script must contain at least one segment",
    )?;
    check(
        voice.len()? == cap.len()?,
        "voice_script and caption_script must have equal length",
    )?;
    ordered(&voice, "voice_script beat indices must be exactly 0..N-1")?;
    ordered(&cap, "caption_script beat indices must be exactly 0..N-1")?;
    for v in voice.try_iter()? {
        check(
            v?.getattr("text")?.call_method0("strip")?.is_truthy()?,
            "voice_script segments must contain non-empty dialogue",
        )?;
    }
    seals(
        obj,
        "package_digest",
        "package_digest does not match ScriptPackageV2 payload",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn plan<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let beats = obj.getattr("beats")?;
    check(beats.is_truthy()?, "beats must contain at least one beat")?;
    ordered(&beats, "beat indices must be exactly 0..N-1 in array order")?;
    let mut prior = None;
    let mut valid = true;
    for it in obj.getattr("beat_role_intents")?.try_iter()? {
        let idx = it?.getattr("beat_index")?;
        if let Some(last) = prior {
            check(
                idx.ge(last)?,
                "beat_role_intents must be ordered by beat_index",
            )?;
        }
        valid &= idx.ge(0)? && idx.lt(beats.len()?)?;
        prior = Some(idx);
    }
    check(valid, "beat_role_intents beat_index out of range")?;
    seals(
        obj,
        "plan_digest",
        "plan_digest does not match BeatPlanV2 payload",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn result<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let status = obj.getattr("status")?;
    let package = obj.getattr("script_package")?;
    let plan = obj.getattr("beat_plan")?;
    let reason = obj.getattr("block_reason")?;
    if status.eq("ok")? {
        check(
            !package.is_none() && !plan.is_none(),
            "ok result requires script_package and beat_plan",
        )?;
        check(
            plan.getattr("script_package_digest")?
                .eq(package.getattr("package_digest")?)?,
            "beat_plan.script_package_digest must match script_package.package_digest",
        )?;
        check(reason.is_none(), "ok result must not carry block_reason")?;
    } else {
        check(
            package.is_none() && plan.is_none(),
            format!("{status} result must not carry script_package/beat_plan"),
        )?;
        check(
            reason.is_truthy()?,
            format!("{status} result requires block_reason"),
        )?;
    }
    seals(
        obj,
        "content_digest",
        "content_digest does not match AresCreateScriptResultV2 payload",
    )?;
    Ok(obj.clone())
}
fn field_names<'p>(py: Python<'p>, obj: &Bound<'p, PyDict>, spec: &[(&str, &str)]) -> PyResult<()> {
    let module = py.import(MOD)?;
    for &(k, cls) in spec {
        obj.set_item(
            k,
            py.import("builtins")?
                .call_method1("sorted", (module.getattr(cls)?.getattr("model_fields")?,))?,
        )?;
    }
    Ok(())
}
#[pyfunction]
fn ares_identity_schema_descriptor_v2(py: Python<'_>) -> PyResult<Bound<'_, PyDict>> {
    let d = PyDict::new(py);
    field_names(
        py,
        &d,
        &[
            ("speaker_fields", "AresSpeakerSlotV2"),
            ("voice_spec_fields", "VoiceSpecV1"),
        ],
    )?;
    for (k, values) in [
        (
            "speaker_invariants",
            &[
                "face_id_and_voice_id_sealed_together",
                "identity_binding_digest_matches_subject_face_voice",
            ][..],
        ),
        (
            "identity_invariants",
            &[
                "speaker_face_voice_atomic_binding",
                "speaker_roles_unique",
                "voice_spec_requires_exactly_one_speaker",
                "voice_spec_subject_matches_speaker",
            ][..],
        ),
        (
            "voice_spec_invariants",
            &[
                "approved_examples_3_to_5",
                "voice_spec_digest_matches_content",
            ][..],
        ),
    ] {
        d.set_item(k, values.to_vec())?;
    }
    Ok(d)
}
#[pyfunction]
fn ares_create_script_request_schema_descriptor_v2(py: Python<'_>) -> PyResult<Bound<'_, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("contract_version", "AresCreateScriptRequest.v2")?;
    field_names(
        py,
        &d,
        &[
            ("fields", "AresCreateScriptRequestV2"),
            ("authority_fields", "AresAuthorityV2"),
            ("identity_fields", "AresIdentitySealedV2"),
            ("product_fields", "AresProductFactsSealedV2"),
            ("evidence_fields", "AresEvidenceAndClaimsSealedV2"),
            ("hook_fields", "AresHookDirectiveV2"),
            ("constraints_fields", "AresCreativeConstraintsV2"),
        ],
    )?;
    d.call_method1("update", (ares_identity_schema_descriptor_v2(py)?,))?;
    Ok(d)
}
fn sha<'p>(d: &Obj<'p>) -> PyResult<Obj<'p>> {
    d.py()
        .import("hiob_contracts.factory")?
        .call_method1("sha256_digest", (d,))
}
#[pyfunction]
fn ares_create_script_request_schema_digest(py: Python<'_>) -> PyResult<Obj<'_>> {
    sha(ares_create_script_request_schema_descriptor_v2(py)?.as_any())
}
#[pyfunction]
fn ares_create_script_result_schema_digest(py: Python<'_>) -> PyResult<Obj<'_>> {
    let d = PyDict::new(py);
    d.set_item("contract_version", "AresCreateScriptResult.v2")?;
    field_names(
        py,
        &d,
        &[
            ("fields", "AresCreateScriptResultV2"),
            ("package_fields", "ScriptPackageV2"),
            ("plan_fields", "BeatPlanV2"),
        ],
    )?;
    sha(d.as_any())
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    imports(m, "typing", &["Any", "Literal", "Mapping"])?;
    imports(
        m,
        "pydantic",
        &[
            "BaseModel",
            "Field",
            "field_serializer",
            "field_validator",
            "model_validator",
        ],
    )?;
    imports(
        m,
        "hiob_contracts.ares_script_revision_v1",
        &[
            "AresBeatV1",
            "AresScriptSegmentV1",
            "DigestStr",
            "NonBlankStr",
            "NonEmptyStr",
            "NonNegativeInt",
            "UtcTimestamp",
            "_FROZEN_STRICT",
            "_FrozenMapping",
            "_deep_freeze_json",
            "_json_value",
            "_validate_json",
            "canonical_contract_digest_v1",
        ],
    )?;
    imports(
        m,
        "hiob_contracts.factory",
        &["KarmaEdgeReceipt", "sha256_digest"],
    )?;
    imports(
        m,
        "hiob_contracts.character_identity_v1",
        &["character_identity_binding_errors_v1"],
    )?;
    imports(m, "hiob_contracts.voice_spec_v1", &["VoiceSpecV1"])?;
    imports(m, "hiob_contracts.provenance", &["ClaimProvenance"])?;
    m.add_function(wrap_pyfunction!(ares_identity_schema_descriptor_v2, m)?)?;
    m.add_function(wrap_pyfunction!(
        ares_create_script_request_schema_descriptor_v2,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        ares_create_script_request_schema_digest,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        ares_create_script_result_schema_digest,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(request_content_digest, m)?)?;
    let raw = include_str!("schema/ares_create_script_v2.json");
    let specs = schema(m, raw)?;
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "AresAuthorityV2",
            Some(("_require_accepted_p2a", wrap_pyfunction!(accepted, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "AresSpeakerSlotV2",
            Some(("_atomic_face_and_voice", wrap_pyfunction!(speaker, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "AresIdentitySealedV2",
            &validators,
            "_speakers_tuple",
            &["speakers"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(to_tuple, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "AresIdentitySealedV2",
            Some(("_unique_roles", wrap_pyfunction!(roles, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "AresProductFactsSealedV2",
            &validators,
            "_usp_tuple",
            &["usp_lines"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(to_tuple, m)?,
        )?;
        field_method(
            m,
            "AresProductFactsSealedV2",
            &validators,
            "_freeze_facts",
            &["facts_block"],
            FieldMethod::Validate("after"),
            wrap_pyfunction!(facts, m)?,
        )?;
        field_method(
            m,
            "AresProductFactsSealedV2",
            &validators,
            "_serialize_facts_block",
            &["facts_block"],
            FieldMethod::Serialize,
            wrap_pyfunction!(serialize, m)?,
        )?;
        model_with_validators(m, &specs, "AresProductFactsSealedV2", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "AresClaimRefV2", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "AresEvidenceAndClaimsSealedV2",
            &validators,
            "_to_tuple",
            &["claims", "voc_quotes", "allowed_claim_ids"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(to_tuple, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "AresEvidenceAndClaimsSealedV2",
            Some(("_claim_ids_consistent", wrap_pyfunction!(claims, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "AresHookDirectiveV2", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "AresCreativeConstraintsV2",
            &validators,
            "_phrase_tuple",
            &["banned_phrases", "required_phrases"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(to_tuple, m)?,
        )?;
        model_with_validators(m, &specs, "AresCreativeConstraintsV2", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "AresCreateScriptRequestV2",
            Some((
                "_authority_digests_match_payloads",
                wrap_pyfunction!(request, m)?,
            )),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "ScriptPackageV2",
            &validators,
            "_segments_to_tuples",
            &["voice_script", "caption_script"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(to_tuple, m)?,
        )?;
        field_method(
            m,
            "ScriptPackageV2",
            &validators,
            "_freeze_master",
            &["master_sales_script"],
            FieldMethod::Validate("after"),
            wrap_pyfunction!(master, m)?,
        )?;
        field_method(
            m,
            "ScriptPackageV2",
            &validators,
            "_freeze_pronunciation",
            &["pronunciation_overrides"],
            FieldMethod::Validate("after"),
            wrap_pyfunction!(pronunciation, m)?,
        )?;
        field_method(
            m,
            "ScriptPackageV2",
            &validators,
            "_serialize_frozen_mappings",
            &["master_sales_script", "pronunciation_overrides"],
            FieldMethod::Serialize,
            wrap_pyfunction!(serialize, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "ScriptPackageV2",
            Some(("_bind_content", wrap_pyfunction!(package, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "AresBeatRoleIntentV2",
            &validators,
            "_roles_tuple",
            &["roles"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(to_tuple, m)?,
        )?;
        model_with_validators(m, &specs, "AresBeatRoleIntentV2", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "BeatPlanV2",
            &validators,
            "_to_tuple",
            &["beats", "beat_role_intents"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(to_tuple, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "BeatPlanV2",
            Some(("_bind_content", wrap_pyfunction!(plan, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "AresQualityFindingV2", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "AresGenerateProvenanceV2", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "AresGenerateUsageV2", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "AresCreateScriptResultV2",
            &validators,
            "_findings_tuple",
            &["quality_findings"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(to_tuple, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "AresCreateScriptResultV2",
            Some(("_status_payload_rules", wrap_pyfunction!(result, m)?)),
            &validators,
        )?;
    }
    crate::typed_fields::finish_exports(m, raw)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generation_authority_and_sealed_script_artifacts_match_the_accepted_contract() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(MOD)?;
            crate::model_cases::check(&m, include_str!("../tests/native/ares-script-v2.json"))?;
            let descriptor = m.call_method0("ares_create_script_request_schema_descriptor_v2")?;
            assert!(m
                .call_method0("ares_create_script_request_schema_digest")?
                .eq(sha(&descriptor)?)?);
            Ok(())
        })
        .unwrap()
    }
}
