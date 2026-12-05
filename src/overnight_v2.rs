use crate::{
    classes::instance_method,
    typed_fields::{field_method, imports, model_with_validators, schema, FieldMethod},
};
use pyo3::{
    exceptions::PyValueError,
    prelude::*,
    types::{PyDict, PyFloat, PyFrozenSet, PyInt, PyList, PyString},
};
use sha2::{Digest, Sha256};
type Obj<'a> = Bound<'a, PyAny>;
const MOD: &str = "hiob_contracts.overnight_first_customer_v2";
fn check(ok: bool, msg: impl Into<String>) -> PyResult<()> {
    if ok {
        Ok(())
    } else {
        Err(PyValueError::new_err(msg.into()))
    }
}
#[pyfunction]
fn _parse_utc_instant<'p>(py: Python<'p>, value: &str) -> PyResult<Obj<'p>> {
    let instant = format!(
        "{}+00:00",
        value
            .chars()
            .take(value.chars().count().saturating_sub(1))
            .collect::<String>()
    );
    py.import(MOD)?
        .getattr("datetime")?
        .call_method1("fromisoformat", (instant,))
}
#[pyfunction]
fn _valid_utc(py: Python<'_>, value: &str) -> PyResult<String> {
    check(
        py.import(MOD)?
            .getattr("_UTC_RE")?
            .call_method1("fullmatch", (value,))?
            .is_truthy()?,
        "timestamp must be an ISO-8601 UTC value ending in Z",
    )?;
    _parse_utc_instant(py, value).map_err(|err| {
        let msg = PyValueError::new_err("timestamp is not a valid calendar value");
        msg.set_cause(py, Some(err));
        msg
    })?;
    Ok(value.to_owned())
}
#[pyfunction]
fn _non_empty(value: &Obj<'_>, field: &str) -> PyResult<String> {
    let v = value
        .cast::<PyString>()
        .ok()
        .map(|v| v.call_method0("strip"))
        .transpose()?;
    if let Some(v) = v {
        if v.is_truthy()? {
            return v.extract();
        }
    }
    Err(PyValueError::new_err(format!(
        "{field} must be a non-empty string"
    )))
}
#[pyfunction]
fn _digest(value: &Obj<'_>, field: &str) -> PyResult<String> {
    check(
        value.is_instance_of::<PyString>()
            && value
                .py()
                .import(MOD)?
                .call_method1("is_digest", (value,))?
                .is_truthy()?,
        format!("{field} must be sha256:<64 lowercase hex>"),
    )?;
    value.extract()
}
#[pyfunction]
fn _sha256_text(material: &str) -> String {
    format!("{:x}", Sha256::digest(material.as_bytes()))
}
fn order_key(value: &Obj<'_>) -> PyResult<String> {
    check(
        value.is_instance_of::<PyString>()
            && value
                .py()
                .import(MOD)?
                .getattr("_KEY_RE")?
                .call_method1("fullmatch", (value,))?
                .is_truthy()?,
        "customer_order_key must be 64 lowercase hex",
    )?;
    value.extract()
}
#[pyfunction]
fn derive_customer_order_key_v2(
    workspace_id: &Obj<'_>,
    customer_external_order_id: &Obj<'_>,
) -> PyResult<String> {
    Ok(_sha256_text(&format!(
        "{}|{}",
        _non_empty(workspace_id, "workspace_id")?,
        _non_empty(customer_external_order_id, "customer_external_order_id")?
    )))
}
#[pyfunction]
fn derive_effect_key_v2(
    customer_order_key: &Obj<'_>,
    approved_script_digest: &Obj<'_>,
    effect_kind: &Obj<'_>,
    asset_slot: &Obj<'_>,
) -> PyResult<String> {
    Ok(_sha256_text(&format!(
        "{}|{}|{}|{}",
        order_key(customer_order_key)?,
        _digest(approved_script_digest, "approved_script_digest")?,
        _non_empty(effect_kind, "effect_kind")?,
        _non_empty(asset_slot, "asset_slot")?
    )))
}
#[pyfunction]
fn derive_editor_approval_digest_v2<'p>(
    customer_order_key: &Obj<'p>,
    approved_script_digest: &Obj<'p>,
    timeline_digest: &Obj<'p>,
    media_manifest_digest: &Obj<'p>,
    render_policy_digest: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let py = customer_order_key.py();
    let body = PyDict::new(py);
    body.set_item("customer_order_key", order_key(customer_order_key)?)?;
    for (k, v) in [
        ("approved_script_digest", approved_script_digest),
        ("timeline_digest", timeline_digest),
        ("media_manifest_digest", media_manifest_digest),
        ("render_policy_digest", render_policy_digest),
    ] {
        body.set_item(k, _digest(v, k)?)?;
    }
    py.import(MOD)?.call_method1("sha256_digest", (body,))
}
#[pyfunction(signature=(value,path="canonical_order_payload"))]
fn _validate_json_value(value: &Obj<'_>, path: &str) -> PyResult<()> {
    if value.is_none() || value.is_instance_of::<PyString>() || value.is_instance_of::<PyInt>() {
        return Ok(());
    }
    if value.is_instance_of::<PyFloat>() {
        return check(
            value.extract::<f64>()?.is_finite(),
            format!("{path} contains a non-finite number"),
        );
    }
    if value.is_instance_of::<PyList>() {
        return _validate_json_sequence(value, path);
    }
    if value.is_instance_of::<PyDict>() {
        return _validate_json_mapping(value, path);
    }
    Err(PyValueError::new_err(format!(
        "{path} contains non-JSON value {}",
        value.get_type().name()?
    )))
}
#[pyfunction]
fn _validate_json_sequence(value: &Obj<'_>, path: &str) -> PyResult<()> {
    for (i, item) in value.try_iter()?.enumerate() {
        _validate_json_value(&item?, &format!("{path}[{i}]"))?
    }
    Ok(())
}
#[pyfunction]
fn _validate_json_mapping(value: &Obj<'_>, path: &str) -> PyResult<()> {
    for item in value.call_method0("items")?.try_iter()? {
        let pair = item?;
        let key = pair.get_item(0)?;
        check(
            key.is_instance_of::<PyString>(),
            format!("{path} contains a non-string key"),
        )?;
        check(
            !value
                .py()
                .import(MOD)?
                .getattr("_EPHEMERAL_ORDER_FIELDS")?
                .contains(&key)?,
            format!("{path} cannot contain ephemeral field {}", key.repr()?),
        )?;
        _validate_json_value(&pair.get_item(1)?, &format!("{path}.{key}"))?
    }
    Ok(())
}
#[pyfunction]
fn _validate_revisions<'p>(value: &Obj<'p>, field: &str) -> PyResult<Obj<'p>> {
    check(
        value.is_truthy()?,
        format!("{field} must contain at least one revision"),
    )?;
    for key in value.try_iter()? {
        let key = key?;
        check(
            key.is_instance_of::<PyString>() && key.call_method0("strip")?.is_truthy()?,
            format!("{field} contains an empty component name"),
        )?
    }
    Ok(value.clone())
}
#[pyfunction]
fn bind_identity<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let payload = obj.getattr("canonical_order_payload")?;
    check(
        payload.is_truthy()?,
        "canonical_order_payload must not be empty",
    )?;
    _validate_json_value(&payload, "canonical_order_payload")?;
    check(
        obj.getattr("canonical_order_digest")?.eq(obj
            .py()
            .import(MOD)?
            .call_method1("sha256_digest", (payload,))?)?,
        "canonical_order_digest does not match canonical_order_payload",
    )?;
    check(
        obj.getattr("customer_order_key")?
            .eq(derive_customer_order_key_v2(
                &obj.getattr("workspace_id")?,
                &obj.getattr("customer_external_order_id")?,
            )?)?,
        "customer_order_key does not match external order identity",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn bind_digest<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let expected = derive_editor_approval_digest_v2(
        &obj.getattr("customer_order_key")?,
        &obj.getattr("approved_script_digest")?,
        &obj.getattr("timeline_digest")?,
        &obj.getattr("media_manifest_digest")?,
        &obj.getattr("render_policy_digest")?,
    )?;
    check(
        obj.getattr("editor_approval_digest")?.eq(expected)?,
        "editor_approval_digest does not match approved inputs",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn bind_effect_key<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let expected = derive_effect_key_v2(
        &obj.getattr("customer_order_key")?,
        &obj.getattr("approved_script_digest")?,
        &obj.getattr("effect_kind")?,
        &obj.getattr("asset_slot")?,
    )?;
    check(
        obj.getattr("effect_key")?.eq(expected)?,
        "effect_key does not match immutable paid-effect inputs",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn _validate_paid_attempt_state(attempt: &Obj<'_>) -> PyResult<()> {
    let state = attempt.getattr("state")?.extract::<String>()?;
    check(
        state == "PLANNED" || !attempt.getattr("fencing_token")?.lt(1)?,
        "claimed or terminal attempts require a positive fencing_token",
    )?;
    if matches!(state.as_str(), "CLAIMED" | "PROVIDER_STARTING") {
        check(
            !attempt.getattr("lease_owner")?.is_none()
                && !attempt.getattr("lease_expires_at_utc")?.is_none(),
            "claimed/provider-starting attempts require an active lease",
        )?
    }
    if matches!(state.as_str(), "PROVIDER_STARTED" | "SUCCEEDED") {
        check(
            !attempt.getattr("provider_job_id")?.is_none(),
            format!("{state} requires provider_job_id"),
        )?
    }
    check(
        state != "SUCCEEDED" || !attempt.getattr("response_digest")?.is_none(),
        "SUCCEEDED requires response_digest",
    )
}
#[pyfunction]
fn _validate_paid_attempt_cost(attempt: &Obj<'_>) -> PyResult<()> {
    let curr = attempt.getattr("cost_currency")?;
    let amount = attempt.getattr("cost_amount")?;
    check(
        curr.is_none() == amount.is_none(),
        "cost_currency and cost_amount must be present together",
    )?;
    check(
        curr.is_none() || curr.eq(attempt.getattr("currency")?)?,
        "cost_currency must match authorized currency",
    )?;
    check(
        amount.is_none() || !amount.gt(attempt.getattr("spend_ceiling")?)?,
        "cost_amount exceeds authorized spend_ceiling",
    )
}
#[pyfunction]
fn _validate_paid_attempt_timestamps(attempt: &Obj<'_>) -> PyResult<()> {
    let date = |k| _parse_utc_instant(attempt.py(), &attempt.getattr(k)?.extract::<String>()?);
    check(
        !date("updated_at_utc")?.lt(date("created_at_utc")?)?,
        "updated_at_utc cannot precede created_at_utc",
    )
}
#[pyfunction]
fn bind_and_check_state<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    bind_effect_key(obj)?;
    _validate_paid_attempt_state(obj)?;
    _validate_paid_attempt_cost(obj)?;
    _validate_paid_attempt_timestamps(obj)?;
    Ok(obj.clone())
}
#[pyfunction]
fn allows_new_attempt(obj: &Obj<'_>) -> PyResult<bool> {
    Ok(matches!(
        obj.getattr("state")?.extract::<String>()?.as_str(),
        "PLANNED" | "FAILED_CONFIRMED" | "NOT_STARTED_CONFIRMED"
    ))
}
#[pyfunction]
fn matches_output_bytes(obj: &Obj<'_>, data: &Obj<'_>) -> PyResult<bool> {
    let sha = obj
        .py()
        .import("hashlib")?
        .call_method1("sha256", (data,))?
        .call_method0("hexdigest")?;
    sha.eq(obj.getattr("output_sha256")?)
}
#[pyfunction]
fn revisions<'p>(_cls: &Obj<'p>, value: &Obj<'p>, info: &Obj<'p>) -> PyResult<Obj<'p>> {
    _validate_revisions(value, &info.getattr("field_name")?.extract::<String>()?)
}
fn match_fields(obj: &Obj<'_>, other: &Obj<'_>, fields: &[(&str, &str)]) -> PyResult<bool> {
    for (l, r) in fields {
        if !obj.getattr(*l)?.eq(other.getattr(*r)?)? {
            return Ok(false);
        }
    }
    Ok(true)
}
#[pyfunction]
fn script_binds(
    obj: &Obj<'_>,
    order: &Obj<'_>,
    script_digest: &Obj<'_>,
    policy_digest: &Obj<'_>,
) -> PyResult<bool> {
    Ok(match_fields(
        obj,
        order,
        &[
            ("customer_order_key", "customer_order_key"),
            ("workspace_id", "workspace_id"),
            ("order_digest", "canonical_order_digest"),
        ],
    )? && obj.getattr("script_digest")?.eq(script_digest)?
        && obj.getattr("policy_digest")?.eq(policy_digest)?)
}
#[pyfunction]
fn editor_binds(obj: &Obj<'_>, script_receipt: &Obj<'_>) -> PyResult<bool> {
    match_fields(
        obj,
        script_receipt,
        &[
            ("customer_order_key", "customer_order_key"),
            ("workspace_id", "workspace_id"),
            ("approved_script_digest", "script_digest"),
            ("render_policy_digest", "policy_digest"),
        ],
    )
}
#[pyfunction]
fn render_binds(obj: &Obj<'_>, editor_receipt: &Obj<'_>) -> PyResult<bool> {
    match_fields(
        obj,
        editor_receipt,
        &[
            ("customer_order_key", "customer_order_key"),
            ("workspace_id", "workspace_id"),
            ("editor_approval_digest", "editor_approval_digest"),
        ],
    )
}
#[pyfunction]
fn attempt_binds(obj: &Obj<'_>, intent: &Obj<'_>) -> PyResult<bool> {
    for k in [
        "effect_key",
        "customer_order_key",
        "workspace_id",
        "approved_script_digest",
        "effect_kind",
        "asset_slot",
        "request_digest",
        "spend_ceiling",
        "currency",
    ] {
        if !obj.getattr(k)?.eq(intent.getattr(k)?)? {
            return Ok(false);
        }
    }
    Ok(true)
}
#[pyfunction]
fn validate_creative_order_v2<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.py()
        .import(MOD)?
        .getattr("CreativeOrderV2")?
        .call_method1("model_validate", (obj,))
}
#[pyfunction]
fn validate_script_approval_receipt_v2<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.py()
        .import(MOD)?
        .getattr("ScriptApprovalReceiptV2")?
        .call_method1("model_validate", (obj,))
}
#[pyfunction]
fn validate_editor_approval_receipt_v2<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.py()
        .import(MOD)?
        .getattr("EditorApprovalReceiptV2")?
        .call_method1("model_validate", (obj,))
}
#[pyfunction]
fn validate_paid_effect_intent_v2<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.py()
        .import(MOD)?
        .getattr("PaidEffectIntentV2")?
        .call_method1("model_validate", (obj,))
}
#[pyfunction]
fn validate_paid_effect_attempt_v2<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.py()
        .import(MOD)?
        .getattr("PaidEffectAttemptV2")?
        .call_method1("model_validate", (obj,))
}
#[pyfunction]
fn validate_verified_render_receipt_v2<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.py()
        .import(MOD)?
        .getattr("VerifiedRenderReceiptV2")?
        .call_method1("model_validate", (obj,))
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    imports(m, "datetime", &["datetime"])?;
    imports(m, "typing", &["Annotated", "Any", "Literal", "Mapping"])?;
    imports(
        m,
        "pydantic",
        &[
            "AfterValidator",
            "BaseModel",
            "ConfigDict",
            "Field",
            "StringConstraints",
            "field_validator",
            "model_validator",
        ],
    )?;
    imports(
        m,
        "hiob_contracts.factory.digest",
        &["is_digest", "sha256_digest"],
    )?;
    m.add_function(wrap_pyfunction!(_valid_utc, m)?)?;
    m.add_function(wrap_pyfunction!(_non_empty, m)?)?;
    m.add_function(wrap_pyfunction!(_digest, m)?)?;
    m.add_function(wrap_pyfunction!(_sha256_text, m)?)?;
    m.add_function(wrap_pyfunction!(derive_customer_order_key_v2, m)?)?;
    m.add_function(wrap_pyfunction!(derive_effect_key_v2, m)?)?;
    m.add_function(wrap_pyfunction!(derive_editor_approval_digest_v2, m)?)?;
    m.add_function(wrap_pyfunction!(_validate_json_value, m)?)?;
    m.add_function(wrap_pyfunction!(_validate_json_sequence, m)?)?;
    m.add_function(wrap_pyfunction!(_validate_json_mapping, m)?)?;
    m.add_function(wrap_pyfunction!(_validate_revisions, m)?)?;
    m.add_function(wrap_pyfunction!(_validate_paid_attempt_state, m)?)?;
    m.add_function(wrap_pyfunction!(_validate_paid_attempt_cost, m)?)?;
    m.add_function(wrap_pyfunction!(_validate_paid_attempt_timestamps, m)?)?;
    m.add_function(wrap_pyfunction!(_parse_utc_instant, m)?)?;
    m.add_function(wrap_pyfunction!(validate_creative_order_v2, m)?)?;
    m.add_function(wrap_pyfunction!(validate_script_approval_receipt_v2, m)?)?;
    m.add_function(wrap_pyfunction!(validate_editor_approval_receipt_v2, m)?)?;
    m.add_function(wrap_pyfunction!(validate_paid_effect_intent_v2, m)?)?;
    m.add_function(wrap_pyfunction!(validate_paid_effect_attempt_v2, m)?)?;
    m.add_function(wrap_pyfunction!(validate_verified_render_receipt_v2, m)?)?;
    for name in ["re", "hashlib", "math"] {
        m.add(name, m.py().import(name)?)?;
    }
    m.add(
        "_KEY_RE",
        m.getattr("re")?
            .call_method1("compile", (r"^[0-9a-f]{64}$",))?,
    )?;
    m.add(
        "_UTC_RE",
        m.getattr("re")?.call_method1(
            "compile",
            (r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d{1,6})?Z$",),
        )?,
    )?;
    m.add(
        "_EPHEMERAL_ORDER_FIELDS",
        PyFrozenSet::new(
            m.py(),
            ["run_id", "attempt_id", "lease_id", "provider_job_id"],
        )?,
    )?;
    m.add(
        "_utc_after_validator",
        m.call_method1("AfterValidator", (m.getattr("_valid_utc")?,))?,
    )?;
    let raw = include_str!("schema/overnight_first_customer_v2.json");
    let specs = schema(m, raw)?;
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "CreativeOrderV2",
            Some(("_bind_identity", wrap_pyfunction!(bind_identity, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "ScriptApprovalReceiptV2", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "EditorApprovalReceiptV2",
            Some(("_bind_digest", wrap_pyfunction!(bind_digest, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "PaidEffectIntentV2",
            Some(("_bind_effect_key", wrap_pyfunction!(bind_effect_key, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "PaidEffectAttemptV2",
            Some((
                "_bind_and_check_state",
                wrap_pyfunction!(bind_and_check_state, m)?,
            )),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "VerifiedRenderReceiptV2",
            &validators,
            "_non_empty_revisions",
            &["source_revisions", "deployed_revisions"],
            FieldMethod::Validate("after"),
            wrap_pyfunction!(revisions, m)?,
        )?;
        model_with_validators(m, &specs, "VerifiedRenderReceiptV2", None, &validators)?;
    }
    for (c, n, f) in [
        (
            "ScriptApprovalReceiptV2",
            "binds",
            wrap_pyfunction!(script_binds, m)?,
        ),
        (
            "EditorApprovalReceiptV2",
            "binds",
            wrap_pyfunction!(editor_binds, m)?,
        ),
        (
            "VerifiedRenderReceiptV2",
            "binds",
            wrap_pyfunction!(render_binds, m)?,
        ),
        (
            "VerifiedRenderReceiptV2",
            "matches_output_bytes",
            wrap_pyfunction!(matches_output_bytes, m)?,
        ),
        (
            "PaidEffectAttemptV2",
            "binds",
            wrap_pyfunction!(attempt_binds, m)?,
        ),
        (
            "PaidEffectAttemptV2",
            "allows_new_attempt",
            wrap_pyfunction!(allows_new_attempt, m)?,
        ),
    ] {
        m.getattr(c)?
            .setattr(n, instance_method(m, c, n, f.into_any())?)?;
    }
    crate::typed_fields::finish_exports(m, raw)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strictly_sealed_orders_effect_leases_and_render_receipts() {
        Python::attach(|py| -> PyResult<()> {
            let module = py.import(MOD)?;
            let samples = py.import("json")?.call_method1(
                "loads",
                (include_str!("../tests/native/overnight-v2.json"),),
            )?;
            let models = PyDict::new(py);
            for name in [
                "CreativeOrderV2",
                "ScriptApprovalReceiptV2",
                "EditorApprovalReceiptV2",
                "PaidEffectIntentV2",
                "PaidEffectAttemptV2",
                "VerifiedRenderReceiptV2",
            ] {
                let cls = module.getattr(name)?;
                let wire = samples.get_item(name)?.cast_into::<PyDict>()?;
                let parsed = cls.call_method1("model_validate", (&wire,))?;
                models.set_item(name, &parsed)?;
                for field in ["workspace_id", "contract_version"] {
                    let missing = wire.copy()?;
                    missing.del_item(field)?;
                    assert!(cls.call_method1("model_validate", (missing,)).is_err());
                    let altered = wire.copy()?;
                    altered.set_item(field, 42)?;
                    assert!(cls.call_method1("model_validate", (altered,)).is_err());
                }
                let extra = wire.copy()?;
                extra.set_item("new_field", true)?;
                assert!(cls.call_method1("model_validate", (extra,)).is_err());
            }
            let model = |n: &str| {
                models
                    .get_item(n)?
                    .ok_or_else(|| PyValueError::new_err(n.to_string()))
            };
            let script = model("ScriptApprovalReceiptV2")?;
            let editor = model("EditorApprovalReceiptV2")?;
            let attempt = model("PaidEffectAttemptV2")?;
            let intent = model("PaidEffectIntentV2")?;
            let render = model("VerifiedRenderReceiptV2")?;
            assert!(script
                .call_method1(
                    "binds",
                    (
                        model("CreativeOrderV2")?,
                        script.getattr("script_digest")?,
                        script.getattr("policy_digest")?
                    )
                )?
                .is_truthy()?);
            assert!(editor.call_method1("binds", (&script,))?.is_truthy()?);
            assert!(attempt.call_method1("binds", (&intent,))?.is_truthy()?);
            assert!(render.call_method1("binds", (&editor,))?.is_truthy()?);
            let video = py
                .import("builtins")?
                .getattr("bytes")?
                .call_method1("fromhex", (samples.get_item("video")?,))?;
            assert!(render
                .call_method1("matches_output_bytes", (video,))?
                .is_truthy()?);
            assert!(!render
                .call_method1(
                    "matches_output_bytes",
                    (pyo3::types::PyBytes::new(py, b"other"),)
                )?
                .is_truthy()?);
            let fields = PyDict::new(py);
            let opts = PyDict::new(py);
            opts.set_item("update", &fields)?;
            for (state, allowed) in [
                ("PLANNED", true),
                ("FAILED_CONFIRMED", true),
                ("NOT_STARTED_CONFIRMED", true),
                ("CLAIMED", false),
                ("PROVIDER_STARTING", false),
                ("PROVIDER_STARTED", false),
                ("SUCCEEDED", false),
                ("RECONCILE_REQUIRED", false),
            ] {
                fields.set_item("state", state)?;
                assert_eq!(
                    attempt
                        .call_method("model_copy", (), Some(&opts))?
                        .call_method0("allows_new_attempt")?
                        .is_truthy()?,
                    allowed
                );
            }
            for (model, key, value) in [
                ("PaidEffectAttemptV2", "cost_currency", "EUR"),
                (
                    "PaidEffectAttemptV2",
                    "updated_at_utc",
                    "2025-01-01T00:00:00Z",
                ),
                ("EditorApprovalReceiptV2", "timeline_digest", "invalid"),
                ("VerifiedRenderReceiptV2", "qa_verdict", "FAIL"),
                ("CreativeOrderV2", "canonical_order_digest", "invalid"),
            ] {
                let input = samples.get_item(model)?.cast_into::<PyDict>()?.copy()?;
                input.set_item(key, value)?;
                assert!(module
                    .getattr(model)?
                    .call_method1("model_validate", (input,))
                    .is_err());
            }
            Ok(())
        })
        .unwrap()
    }
}
