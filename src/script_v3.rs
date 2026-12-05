use crate::{
    classes::instance_method,
    script_common::{check, ordered, pronunciation, seals, serialize, sha, to_tuple},
    typed_fields::{field_method, imports, model_with_validators, schema, FieldMethod},
};
use pyo3::{
    prelude::*,
    types::{PyDict, PyFrozenSet, PyList, PySet, PyTuple},
};
type Obj<'p> = Bound<'p, PyAny>;
const MOD: &str = "hiob_contracts.ares_create_script_v3";
const REV: &str = "hiob_contracts.ares_script_revision_v1";
const AUTH: [(&str, &str, &str); 5] = [
    ("identity_ref", "parzifal", "identity_lock"),
    ("product_ref", "janus", "product_truth"),
    ("evidence_ref", "artemis", "evidence_bundle"),
    ("hook_ref", "metis", "hook_directive"),
    ("p2a_ref", "karma", "p2a_receipt"),
];
const REF_FIELDS: [&str; 8] = [
    "receipt_id",
    "producer",
    "artifact_type",
    "artifact_digest",
    "source_output_digest",
    "payload_digest",
    "workspace_id",
    "run_id",
];
const ATHENA: [&str; 15] = [
    "shot",
    "shottype",
    "shotplan",
    "camera",
    "cameraangle",
    "cameramode",
    "render",
    "rendermode",
    "productionplan",
    "visualplan",
    "visualprompt",
    "personacast",
    "cast",
    "scenedirection",
    "visualcontext",
];
fn json_value<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    v.py().import(REV)?.call_method1("_json_value", (v,))
}
fn dump<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(v.py());
    kw.set_item("mode", "json")?;
    v.call_method("model_dump", (), Some(&kw))
}
#[pyfunction]
fn _normalize_output_key(key: &Obj<'_>) -> PyResult<String> {
    key.py()
        .import("re")?
        .call_method1("sub", ("[^a-z0-9]", "", key.call_method0("lower")?))?
        .extract()
}
#[pyfunction]
fn _reject_athena_owned_keys(value: &Obj<'_>, path: &str) -> PyResult<()> {
    if value.is_instance(&value.py().import("collections.abc")?.getattr("Mapping")?)? {
        for kv in value.call_method0("items")?.try_iter()? {
            let kv = kv?;
            let k = kv.get_item(0)?.str()?;
            let next = format!("{path}.{k}");
            check(
                !ATHENA.contains(&_normalize_output_key(k.as_any())?.as_str()),
                format!("{next} is owned by Athena, not Ares"),
            )?;
            _reject_athena_owned_keys(&kv.get_item(1)?, &next)?;
        }
    } else if value.is_instance_of::<PyTuple>() || value.is_instance_of::<PyList>() {
        for (i, v) in value.try_iter()?.enumerate() {
            _reject_athena_owned_keys(&v?, &format!("{path}[{i}]"))?;
        }
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)]
#[pyfunction(signature=(*,receipt_id,producer,artifact_type,artifact_digest,source_output_digest,payload_digest,workspace_id,run_id))]
fn authority_ref_receipt_digest_v3<'p>(
    receipt_id: &Obj<'p>,
    producer: &Obj<'p>,
    artifact_type: &Obj<'p>,
    artifact_digest: &Obj<'p>,
    source_output_digest: &Obj<'p>,
    payload_digest: &Obj<'p>,
    workspace_id: &Obj<'p>,
    run_id: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let d = PyDict::new(producer.py());
    d.set_item("contract_version", "AresAuthorityArtifactRefReceipt.v3")?;
    for (k, v) in REF_FIELDS.into_iter().zip([
        receipt_id,
        producer,
        artifact_type,
        artifact_digest,
        source_output_digest,
        payload_digest,
        workspace_id,
        run_id,
    ]) {
        d.set_item(k, v)?;
    }
    sha(d.as_any())
}
#[pyfunction]
fn reference<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    if !obj.getattr("artifact_type")?.eq("p2a_receipt")? {
        let d = PyDict::new(obj.py());
        for k in REF_FIELDS {
            d.set_item(k, obj.getattr(k)?)?;
        }
        check(
            obj.getattr("receipt_digest")?
                .eq(obj.py().import(MOD)?.call_method(
                    "authority_ref_receipt_digest_v3",
                    (),
                    Some(&d),
                )?)?,
            "receipt_digest must bind the canonical authority reference",
        )?;
    }
    Ok(obj.clone())
}
fn owners(obj: &Obj<'_>, projection: bool) -> PyResult<()> {
    for (k, p, ty) in AUTH.iter().take(if projection { 4 } else { 5 }) {
        let r = obj.getattr(*k)?;
        check(
            r.getattr("producer")?.eq(*p)? && r.getattr("artifact_type")?.eq(*ty)?,
            format!("{k} must be issued by {p} as {ty}"),
        )?;
        if projection {
            let s = obj.getattr("scope")?;
            check(
                r.getattr("workspace_id")?.eq(s.getattr("workspace_id")?)?
                    && r.getattr("run_id")?.eq(s.getattr("run_id")?)?,
                format!("{k} must match the projection scope"),
            )?;
        }
    }
    Ok(())
}
#[pyfunction]
fn projection_owners<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    owners(obj, true)?;
    Ok(obj.clone())
}
#[allow(clippy::too_many_arguments)]
#[pyfunction(signature=(*,scope,command_source_output_digest,identity_ref,product_ref,evidence_ref,hook_ref,creative_constraints))]
fn ares_p2a_target_projection_v3<'p>(
    scope: &Obj<'p>,
    command_source_output_digest: &Obj<'p>,
    identity_ref: &Obj<'p>,
    product_ref: &Obj<'p>,
    evidence_ref: &Obj<'p>,
    hook_ref: &Obj<'p>,
    creative_constraints: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let d = PyDict::new(scope.py());
    d.set_item("contract_version", "AresP2ATargetProjection.v3")?;
    for (k, v) in [
        ("scope", scope),
        ("command_source_output_digest", command_source_output_digest),
        ("identity_ref", identity_ref),
        ("product_ref", product_ref),
        ("evidence_ref", evidence_ref),
        ("hook_ref", hook_ref),
        ("creative_constraints", creative_constraints),
    ] {
        d.set_item(k, v)?;
    }
    scope
        .py()
        .import(MOD)?
        .call_method("AresP2ATargetProjectionV3", (), Some(&d))
}
#[pyfunction]
fn ares_p2a_target_projection_v3_schema_descriptor(py: Python<'_>) -> PyResult<Obj<'_>> {
    py.import("json")?
        .call_method1("loads", (include_str!("schema/p2a_projection_v3.json"),))
}
#[pyfunction]
fn ares_p2a_target_projection_v3_schema_digest(py: Python<'_>) -> PyResult<Obj<'_>> {
    sha(&ares_p2a_target_projection_v3_schema_descriptor(py)?)
}
#[pyfunction]
fn _karma_receipt_payload_v3<'p>(receipt: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = receipt.py();
    let kw = PyDict::new(py);
    kw.set_item("mode", "python")?;
    kw.set_item("exclude", PySet::new(py, ["target_input"])?)?;
    let body = receipt.call_method("model_dump", (), Some(&kw))?;
    body.set_item(
        "target_input",
        json_value(&receipt.getattr("target_input")?)?,
    )?;
    json_value(&body)
}
#[pyfunction]
fn karma_receipt_digest_v3<'p>(receipt: &Obj<'p>) -> PyResult<Obj<'p>> {
    receipt.py().import(REV)?.call_method1(
        "canonical_contract_digest_v1",
        (_karma_receipt_payload_v3(receipt)?,),
    )
}
#[pyfunction]
fn freeze_receipt<'p>(_cls: &Obj<'p>, receipt: &Obj<'p>) -> PyResult<Obj<'p>> {
    let v = receipt.getattr("target_input")?;
    if v.is_none() {
        return Ok(receipt.clone());
    }
    let data = PyDict::new(receipt.py());
    data.set_item(
        "target_input",
        receipt
            .py()
            .import(REV)?
            .call_method1("_deep_freeze_json", (v,))?,
    )?;
    let kw = PyDict::new(receipt.py());
    kw.set_item("update", data)?;
    receipt.call_method("model_copy", (), Some(&kw))
}
#[pyfunction]
fn serialize_receipt<'p>(_obj: &Obj<'p>, receipt: &Obj<'p>) -> PyResult<Obj<'p>> {
    _karma_receipt_payload_v3(receipt)
}
#[pyfunction]
fn bundle<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    owners(obj, false)?;
    let receipt = obj.getattr("accepted_p2a_receipt")?;
    for (k, v) in [("edge_id", "p2a"), ("decision", "accepted")] {
        check(
            receipt.getattr(k)?.eq(v)?,
            format!("accepted_p2a_receipt.{k} must be '{v}'"),
        )?;
    }
    let t = receipt.getattr("target_contract")?;
    for (k, v) in [("name", "AresP2ATargetProjection"), ("version", "v3")] {
        check(
            t.getattr(k)?.eq(v)?,
            format!("accepted_p2a_receipt.target_contract.{k} must be '{v}'"),
        )?;
    }
    check(
        t.getattr("schema_digest")?
            .eq(ares_p2a_target_projection_v3_schema_digest(obj.py())?)?,
        "accepted_p2a_receipt target schema digest must match AresP2ATargetProjection.v3",
    )?;
    let target = receipt.getattr("target_input_digest")?;
    check(
        !target.is_none(),
        "accepted_p2a_receipt requires target_input_digest",
    )?;
    let r = obj.getattr("p2a_ref")?;
    check(
        r.getattr("receipt_id")?
            .eq(receipt.getattr("receipt_id")?)?,
        "p2a_ref.receipt_id must match Karma receipt",
    )?;
    check(
        r.getattr("receipt_digest")?
            .eq(karma_receipt_digest_v3(&receipt)?)?,
        "p2a_ref.receipt_digest must match canonical Karma receipt payload",
    )?;
    for k in ["artifact_digest", "payload_digest"] {
        check(
            r.getattr(k)?.eq(&target)?,
            format!("p2a_ref.{k} must match Karma target_input_digest"),
        )?;
    }
    Ok(obj.clone())
}
#[pyfunction]
fn request_scope(obj: &Obj<'_>) -> PyResult<()> {
    let auth = obj.getattr("authority")?;
    let scope = obj.getattr("scope")?;
    for (k, _, _) in AUTH {
        let r = auth.getattr(k)?;
        for f in ["workspace_id", "run_id"] {
            check(
                r.getattr(f)?.eq(scope.getattr(f)?)?,
                format!("authority ref {f} must match request scope"),
            )?;
        }
    }
    let r = auth.getattr("accepted_p2a_receipt")?;
    for f in ["workspace_id", "run_id"] {
        check(
            r.getattr(f)?.eq(scope.getattr(f)?)?,
            format!("Karma receipt {f} must match request scope"),
        )?;
    }
    Ok(())
}
#[pyfunction]
fn canonical_projection<'p>(obj: &Obj<'p>) -> PyResult<(Obj<'p>, Obj<'p>, Obj<'p>)> {
    let auth = obj.getattr("authority")?;
    let r = auth.getattr("accepted_p2a_receipt")?;
    let stored = obj
        .py()
        .import(MOD)?
        .getattr("AresP2ATargetProjectionV3")?
        .call_method1(
            "model_validate",
            (json_value(&r.getattr("target_input")?)?,),
        )?;
    let projection = ares_p2a_target_projection_v3(
        &obj.getattr("scope")?,
        &stored.getattr("command_source_output_digest")?,
        &auth.getattr("identity_ref")?,
        &auth.getattr("product_ref")?,
        &auth.getattr("evidence_ref")?,
        &auth.getattr("hook_ref")?,
        &obj.getattr("creative_constraints")?,
    )?;
    let payload = dump(&projection)?;
    let digest = sha(&payload)?;
    Ok((projection, payload, digest))
}
#[pyfunction]
fn projection_binding(
    obj: &Obj<'_>,
    projection_payload: &Obj<'_>,
    projection_digest: &Obj<'_>,
) -> PyResult<()> {
    let auth = obj.getattr("authority")?;
    let receipt = auth.getattr("accepted_p2a_receipt")?;
    check(
        json_value(&receipt.getattr("target_input")?)?.eq(projection_payload)?,
        "Karma receipt target_input must equal canonical AresP2ATargetProjection.v3",
    )?;
    check(
        receipt
            .getattr("target_input_digest")?
            .eq(projection_digest)?,
        "Karma receipt target_input_digest must bind canonical AresP2ATargetProjection.v3",
    )?;
    let r = auth.getattr("p2a_ref")?;
    check(
        r.getattr("artifact_digest")?.eq(projection_digest)?
            && r.getattr("payload_digest")?.eq(projection_digest)?,
        "p2a_ref digests must bind canonical AresP2ATargetProjection.v3",
    )
}
#[pyfunction]
fn source_coverage(obj: &Obj<'_>, projection: &Obj<'_>) -> PyResult<()> {
    let auth = obj.getattr("authority")?;
    let sources = auth
        .getattr("accepted_p2a_receipt")?
        .getattr("source_output_digests")?;
    let msg="Karma receipt source_output_digests must cover four authority outputs and the Star command output";
    for (k, _, _) in AUTH.iter().take(4) {
        check(
            sources.contains(auth.getattr(*k)?.getattr("source_output_digest")?)?,
            msg,
        )?;
    }
    check(
        sources.contains(projection.getattr("command_source_output_digest")?)?,
        msg,
    )
}
#[pyfunction]
fn sealed_bindings(obj: &Obj<'_>) -> PyResult<()> {
    let auth = obj.getattr("authority")?;
    for (k, name, key) in [
        ("identity_ref", "identity", "identity_lock_digest"),
        ("product_ref", "product_facts", "product_truth_digest"),
        (
            "evidence_ref",
            "evidence_and_claims",
            "evidence_bundle_digest",
        ),
        ("hook_ref", "hook_directive", "directive_digest"),
    ] {
        let r = auth.getattr(k)?;
        let v = obj.getattr(name)?;
        check(
            r.getattr("artifact_digest")?.eq(v.getattr(key)?)?,
            format!("{k}.artifact_digest must match sealed artifact digest"),
        )?;
        check(
            r.getattr("payload_digest")?.eq(sha(&dump(&v)?)?)?,
            format!("{k}.payload_digest must match sealed payload"),
        )?;
    }
    Ok(())
}
#[pyfunction]
fn request<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    request_scope(obj)?;
    let (v, p, d) = canonical_projection(obj)?;
    projection_binding(obj, &p, &d)?;
    source_coverage(obj, &v)?;
    sealed_bindings(obj)?;
    Ok(obj.clone())
}
#[pyfunction]
fn freeze_master<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(value.is_truthy()?, "master_sales_script must not be empty")?;
    let rev = value.py().import(REV)?;
    rev.call_method1("_validate_json", (value, "master_sales_script"))?;
    _reject_athena_owned_keys(value, "master_sales_script")?;
    rev.call_method1("_deep_freeze_json", (value,))
}
#[pyfunction]
fn segment_shape(obj: &Obj<'_>) -> PyResult<usize> {
    let voice = obj.getattr("voice_script")?;
    let cap = obj.getattr("caption_script")?;
    let count = voice.len()?;
    check(count > 0, "voice_script must contain at least one segment")?;
    check(
        cap.len()? == count,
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
    Ok(count)
}
#[pyfunction]
fn master_beats(obj: &Obj<'_>, count: usize) -> PyResult<()> {
    let beats = obj
        .getattr("master_sales_script")?
        .call_method1("get", ("beats",))?;
    check(
        beats.is_instance_of::<PyList>() || beats.is_instance_of::<PyTuple>(),
        "master_sales_script.beats must be a canonical beat array",
    )?;
    check(
        beats.len()? == count,
        "master_sales_script.beats must match script segment count",
    )?;
    for (i, v) in beats.try_iter()?.enumerate() {
        let v = v?;
        check(
            v.is_instance(&obj.py().import("collections.abc")?.getattr("Mapping")?)?,
            "master_sales_script beats must be JSON objects",
        )?;
        check(
            v.call_method1("get", ("beat_index",))?.eq(i)?,
            "master_sales_script beat indices must be exactly 0..N-1",
        )?;
        for (k, s) in [("text", "voice_script"), ("caption", "caption_script")] {
            check(
                v.call_method1("get", (k,))?
                    .eq(obj.getattr(s)?.get_item(i)?.getattr("text")?)?,
                format!("master_sales_script beat {k} must match {s}"),
            )?;
        }
    }
    Ok(())
}
#[pyfunction]
fn package<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    master_beats(obj, segment_shape(obj)?)?;
    seals(
        MOD,
        obj,
        "package_digest",
        "package_digest does not match ScriptPackageV3 payload",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn plan<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    ordered(
        &obj.getattr("beats")?,
        "semantic beat indices must be exactly 0..N-1",
    )?;
    seals(
        MOD,
        obj,
        "plan_digest",
        "plan_digest does not match SemanticBeatPlanV3 payload",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn ok_artifacts(obj: &Obj<'_>) -> PyResult<()> {
    let p = obj.getattr("script_package")?;
    let plan = obj.getattr("semantic_beat_plan")?;
    check(
        !p.is_none() && !plan.is_none(),
        "ok result requires script_package and semantic_beat_plan",
    )?;
    check(
        plan.getattr("script_package_digest")?
            .eq(p.getattr("package_digest")?)?,
        "semantic_beat_plan.script_package_digest must match script_package.package_digest",
    )?;
    let beats = plan.getattr("beats")?;
    check(
        beats.len()? == p.getattr("voice_script")?.len()?,
        "semantic beat count must match script package segments",
    )?;
    for (i, v) in beats.try_iter()?.enumerate() {
        let v = v?;
        for (k, s) in [("text", "voice_script"), ("caption", "caption_script")] {
            check(
                v.getattr(k)?
                    .eq(p.getattr(s)?.get_item(i)?.getattr("text")?)?,
                format!("semantic beat {k} must match {s}"),
            )?;
        }
    }
    check(
        obj.getattr("block_reason")?.is_none(),
        "ok result must not carry block_reason",
    )
}
#[pyfunction]
fn non_ok_artifacts(obj: &Obj<'_>) -> PyResult<()> {
    let status = obj.getattr("status")?;
    check(
        obj.getattr("script_package")?.is_none() && obj.getattr("semantic_beat_plan")?.is_none(),
        format!("{status} result must not carry generated artifacts"),
    )?;
    check(
        obj.getattr("block_reason")?.is_truthy()?,
        format!("{status} result requires block_reason"),
    )
}
#[pyfunction]
fn result<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    if obj.getattr("status")?.eq("ok")? {
        ok_artifacts(obj)?
    } else {
        non_ok_artifacts(obj)?
    }
    seals(
        MOD,
        obj,
        "content_digest",
        "content_digest does not match AresCreateScriptResultV3 payload",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn request_content_digest_v3<'p>(request: &Obj<'p>) -> PyResult<Obj<'p>> {
    request
        .py()
        .import(REV)?
        .call_method1("canonical_contract_digest_v1", (request,))
}
fn descriptor<'p>(
    py: Python<'p>,
    contract: &str,
    specs: &[(&str, &str)],
) -> PyResult<Bound<'p, PyDict>> {
    let m = py.import(MOD)?;
    let d = PyDict::new(py);
    d.set_item("contract_version", contract)?;
    for (k, c) in specs {
        d.set_item(
            *k,
            py.import("builtins")?
                .call_method1("sorted", (m.getattr(*c)?.getattr("model_fields")?,))?,
        )?;
    }
    Ok(d)
}
#[pyfunction]
fn ares_create_script_request_v3_schema_descriptor(py: Python<'_>) -> PyResult<Bound<'_, PyDict>> {
    let d = descriptor(
        py,
        "AresCreateScriptRequest.v3",
        &[
            ("fields", "AresCreateScriptRequestV3"),
            ("scope_fields", "AresRequestScopeV3"),
            ("authority_fields", "AresAuthorityBundleV3"),
            ("authority_ref_fields", "AresAuthorityArtifactRefV3"),
            ("identity_fields", "AresIdentitySealedV2"),
            ("product_fields", "AresProductFactsSealedV2"),
            ("evidence_fields", "AresEvidenceAndClaimsSealedV2"),
            ("hook_fields", "AresHookDirectiveV2"),
            ("constraints_fields", "AresCreativeConstraintsV2"),
        ],
    )?;
    d.call_method1(
        "update",
        (py.import(MOD)?
            .call_method0("ares_identity_schema_descriptor_v2")?,),
    )?;
    Ok(d)
}
#[pyfunction]
fn ares_create_script_request_v3_schema_digest(py: Python<'_>) -> PyResult<Obj<'_>> {
    sha(ares_create_script_request_v3_schema_descriptor(py)?.as_any())
}
#[pyfunction]
fn ares_create_script_result_v3_schema_digest(py: Python<'_>) -> PyResult<Obj<'_>> {
    sha(descriptor(
        py,
        "AresCreateScriptResult.v3",
        &[
            ("fields", "AresCreateScriptResultV3"),
            ("package_fields", "ScriptPackageV3"),
            ("semantic_plan_fields", "SemanticBeatPlanV3"),
            ("semantic_beat_fields", "AresSemanticBeatV3"),
        ],
    )?
    .as_any())
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("re", m.py().import("re")?)?;
    m.add(
        "_ATHENA_OWNED_OUTPUT_KEYS",
        PyFrozenSet::new(m.py(), ATHENA)?,
    )?;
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
        "hiob_contracts.ares_create_script_v2",
        &[
            "AresCreativeConstraintsV2",
            "AresEvidenceAndClaimsSealedV2",
            "AresHookDirectiveV2",
            "AresIdentitySealedV2",
            "AresProductFactsSealedV2",
            "ares_identity_schema_descriptor_v2",
        ],
    )?;
    imports(
        m,
        "hiob_contracts.ares_script_revision_v1",
        &[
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
        "hiob_contracts.ares_v3_make_context_v1",
        &[
            "AresV3MakeContextV1",
            "derive_ares_v3_make_context_digest_v1",
        ],
    )?;
    imports(
        m,
        "hiob_contracts.factory",
        &["KarmaEdgeReceipt", "sha256_digest"],
    )?;
    m.add_function(wrap_pyfunction!(_normalize_output_key, m)?)?;
    m.add_function(wrap_pyfunction!(_reject_athena_owned_keys, m)?)?;
    m.add_function(wrap_pyfunction!(authority_ref_receipt_digest_v3, m)?)?;
    m.add_function(wrap_pyfunction!(ares_p2a_target_projection_v3, m)?)?;
    m.add_function(wrap_pyfunction!(
        ares_p2a_target_projection_v3_schema_descriptor,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        ares_p2a_target_projection_v3_schema_digest,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(_karma_receipt_payload_v3, m)?)?;
    m.add_function(wrap_pyfunction!(karma_receipt_digest_v3, m)?)?;
    m.add_function(wrap_pyfunction!(
        ares_create_script_request_v3_schema_descriptor,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        ares_create_script_request_v3_schema_digest,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        ares_create_script_result_v3_schema_digest,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(request_content_digest_v3, m)?)?;
    let raw = include_str!("schema/ares_create_script_v3.json");
    let specs = schema(m, raw)?;
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "AresRequestScopeV3", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "AresAuthorityArtifactRefV3",
            Some(("_bind_receipt_subject", wrap_pyfunction!(reference, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "AresP2ATargetProjectionV3",
            Some((
                "_require_authority_owners",
                wrap_pyfunction!(projection_owners, m)?,
            )),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "AresAuthorityBundleV3",
            &validators,
            "_freeze_p2a_receipt",
            &["accepted_p2a_receipt"],
            FieldMethod::Validate("after"),
            wrap_pyfunction!(freeze_receipt, m)?,
        )?;
        field_method(
            m,
            "AresAuthorityBundleV3",
            &validators,
            "_serialize_p2a_receipt",
            &["accepted_p2a_receipt"],
            FieldMethod::Serialize,
            wrap_pyfunction!(serialize_receipt, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "AresAuthorityBundleV3",
            Some((
                "_validate_authority_owners_and_p2a",
                wrap_pyfunction!(bundle, m)?,
            )),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "AresCreateScriptRequestV3",
            Some((
                "_bind_scope_authority_and_payloads",
                wrap_pyfunction!(request, m)?,
            )),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "ScriptPackageV3",
            &validators,
            "_segments_to_tuples",
            &["voice_script", "caption_script"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(to_tuple, m)?,
        )?;
        field_method(
            m,
            "ScriptPackageV3",
            &validators,
            "_freeze_master",
            &["master_sales_script"],
            FieldMethod::Validate("after"),
            wrap_pyfunction!(freeze_master, m)?,
        )?;
        field_method(
            m,
            "ScriptPackageV3",
            &validators,
            "_freeze_pronunciation",
            &["pronunciation_overrides"],
            FieldMethod::Validate("after"),
            wrap_pyfunction!(pronunciation, m)?,
        )?;
        field_method(
            m,
            "ScriptPackageV3",
            &validators,
            "_serialize_frozen_mappings",
            &["master_sales_script", "pronunciation_overrides"],
            FieldMethod::Serialize,
            wrap_pyfunction!(serialize, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "ScriptPackageV3",
            Some(("_bind_content", wrap_pyfunction!(package, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "AresSemanticBeatV3",
            &validators,
            "_roles_to_tuple",
            &["role_intents"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(to_tuple, m)?,
        )?;
        model_with_validators(m, &specs, "AresSemanticBeatV3", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "SemanticBeatPlanV3",
            &validators,
            "_beats_to_tuple",
            &["beats"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(to_tuple, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "SemanticBeatPlanV3",
            Some(("_bind_content", wrap_pyfunction!(plan, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "AresQualityFindingV3", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "AresGenerateProvenanceV3", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "AresGenerateUsageV3", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "AresCreateScriptResultV3",
            &validators,
            "_findings_to_tuple",
            &["quality_findings"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(to_tuple, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "AresCreateScriptResultV3",
            Some(("_bind_status_and_content", wrap_pyfunction!(result, m)?)),
            &validators,
        )?;
    }
    for (cls, name, func) in [
        (
            "AresCreateScriptRequestV3",
            "_assert_authority_scope",
            wrap_pyfunction!(request_scope, m)?,
        ),
        (
            "AresCreateScriptRequestV3",
            "_canonical_p2a_projection",
            wrap_pyfunction!(canonical_projection, m)?,
        ),
        (
            "AresCreateScriptRequestV3",
            "_assert_projection_binding",
            wrap_pyfunction!(projection_binding, m)?,
        ),
        (
            "AresCreateScriptRequestV3",
            "_assert_source_coverage",
            wrap_pyfunction!(source_coverage, m)?,
        ),
        (
            "AresCreateScriptRequestV3",
            "_assert_sealed_payload_bindings",
            wrap_pyfunction!(sealed_bindings, m)?,
        ),
        (
            "ScriptPackageV3",
            "_assert_segment_shape",
            wrap_pyfunction!(segment_shape, m)?,
        ),
        (
            "ScriptPackageV3",
            "_assert_master_beats",
            wrap_pyfunction!(master_beats, m)?,
        ),
        (
            "AresCreateScriptResultV3",
            "_assert_ok_artifacts",
            wrap_pyfunction!(ok_artifacts, m)?,
        ),
        (
            "AresCreateScriptResultV3",
            "_assert_non_ok_artifacts",
            wrap_pyfunction!(non_ok_artifacts, m)?,
        ),
    ] {
        m.getattr(cls)?
            .setattr(name, instance_method(m, cls, name, func.into_any())?)?;
    }
    crate::typed_fields::finish_exports(m, raw)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scoped_projection_and_pure_artifacts_match_sealed_v2_and_v3_clients() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(MOD)?;
            crate::model_cases::check(&m, include_str!("../tests/native/ares-script-v3.json"))?;
            let root = py.import("hiob_contracts")?;
            for (func, digest) in [
                (
                    "ares_create_script_request_schema_digest",
                    "sha256:d6932ab8403fc7e52aa1b0f85ae969b899b0dbea03192bf4548777e39b4000ca",
                ),
                (
                    "ares_create_script_request_v3_schema_digest",
                    "sha256:18087f9d1af7646a0dbbbb0a399f65a32a3a72767a26a03520f81e6083de948f",
                ),
                (
                    "ares_create_script_result_v3_schema_digest",
                    "sha256:72a50c6d3305b158441328e024d630a9cdd0fe3f974d76bce7ab80d9d52c8de0",
                ),
                (
                    "ares_p2a_target_projection_v3_schema_digest",
                    "sha256:3f535adb7c18e0bafd9a48adfb79e3bd4d33236fc711fcf3f6d5583c457b5510",
                ),
            ] {
                assert!(root.call_method0(func)?.eq(digest)?);
            }
            let receipt = root.getattr("KarmaEdgeReceipt")?.call_method1(
                "model_validate_json",
                (include_str!("../tests/native/karma-p2a-sdk.json"),),
            )?;
            assert!(receipt.getattr("decision")?.eq("accepted")?);
            assert!(receipt
                .getattr("target_contract")?
                .getattr("name")?
                .eq("AresP2ATargetProjection")?);
            assert!(receipt
                .getattr("target_contract")?
                .getattr("version")?
                .eq("v3")?);
            assert!(!receipt.getattr("target_input")?.is_none());
            assert!(receipt
                .call_method1("authorizes", (receipt.getattr("target_input_digest")?,))?
                .is_truthy()?);
            let context = py.import("hiob_contracts.ares_v3_make_context_v1")?;
            crate::model_cases::check(
                &context,
                include_str!("../tests/native/ares-make-context.json"),
            )?;
            for k in [
                "AresV3MakeContextV1",
                "derive_ares_v3_make_context_digest_v1",
            ] {
                assert!(m.getattr(k)?.is(&context.getattr(k)?));
                assert!(m.getattr(k)?.getattr("__module__")?.eq(context.name()?)?);
            }
            for k in [
                "StarMakeReadyRequestV1",
                "StarMakeReadyReceiptV1",
                "StarMakeReadyResolverV1",
                "derive_star_make_ready_request_digest_v1",
                "derive_star_make_ready_command_id_v1",
                "derive_star_make_ready_receipt_digest_v1",
            ] {
                assert!(!root.hasattr(k)?);
                assert!(!root.getattr("__all__")?.contains(k)?);
            }
            assert!(py
                .import("importlib.util")?
                .call_method1("find_spec", ("hiob_contracts.star_make_ready_v1",))?
                .is_none());
            Ok(())
        })
        .unwrap()
    }
}
