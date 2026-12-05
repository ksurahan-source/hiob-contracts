use crate::digest::compact_json;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PySet, PyString};
use sha2::{Digest, Sha256};

const ORDER_FIELDS: &[&str] = &[
    "contract_version",
    "customer_order_key",
    "workspace_id",
    "account_id",
    "brand_id",
    "product_or_listing_id",
    "customer_external_order_id",
    "canonical_order_payload",
    "canonical_order_digest",
    "created_at_utc",
];
const RECEIPT_FIELDS: &[&str] = &[
    "verified_render_receipt_id",
    "customer_order_key",
    "workspace_id",
    "run_id",
    "render_job_id",
    "render_effect_key",
    "editor_approval_digest",
    "output_url",
    "storage_key",
    "output_sha256",
    "output_bytes",
    "duration_ms",
    "video_codec",
    "audio_codec",
    "mechanical_checker_version",
    "qa_checker_version",
    "qa_verdict",
    "qa_evidence_digest",
    "source_revisions",
    "deployed_revisions",
    "created_at_utc",
    "transaction_audit_id",
];

#[pyfunction]
fn _canon<'py>(obj: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyBytes>> {
    compact_json(obj, true)?
        .call_method1("encode", ("utf-8",))?
        .cast_into()
        .map_err(Into::into)
}

#[pyfunction]
fn sha256_hex(data: &Bound<'_, PyAny>) -> PyResult<String> {
    let bytes = if data.is_instance_of::<PyString>() {
        data.call_method1("encode", ("utf-8",))?
    } else {
        data.clone()
    };
    if let Ok(buffer) = bytes.cast::<PyBytes>() {
        return Ok(format!("{:x}", Sha256::digest(buffer.as_bytes())));
    }
    // hashlib preserves buffer-protocol errors and supports unfamiliar providers.
    data.py()
        .import("hashlib")?
        .call_method1("sha256", (bytes,))?
        .call_method0("hexdigest")?
        .extract()
}

fn joined_key(values: &[&Bound<'_, PyAny>]) -> PyResult<String> {
    let parts: PyResult<Vec<_>> = values
        .iter()
        .map(|v| v.call_method1("__format__", ("",)))
        .collect();
    let joined = PyString::new(values[0].py(), "|").call_method1("join", (parts?,))?;
    sha256_hex(&joined)
}

#[pyfunction]
fn customer_order_key(
    workspace_id: &Bound<'_, PyAny>,
    customer_external_order_id: &Bound<'_, PyAny>,
    canonical_order_digest: &Bound<'_, PyAny>,
) -> PyResult<String> {
    joined_key(&[
        workspace_id,
        customer_external_order_id,
        canonical_order_digest,
    ])
}
#[pyfunction]
fn effect_key(
    customer_order_key_value: &Bound<'_, PyAny>,
    approved_script_digest: &Bound<'_, PyAny>,
    effect_kind: &Bound<'_, PyAny>,
    asset_slot: &Bound<'_, PyAny>,
) -> PyResult<String> {
    joined_key(&[
        customer_order_key_value,
        approved_script_digest,
        effect_kind,
        asset_slot,
    ])
}
#[pyfunction]
fn editor_approval_digest(
    customer_order_key_value: &Bound<'_, PyAny>,
    approved_script_digest: &Bound<'_, PyAny>,
    timeline_digest: &Bound<'_, PyAny>,
    media_manifest_digest: &Bound<'_, PyAny>,
    render_policy_digest: &Bound<'_, PyAny>,
) -> PyResult<String> {
    let joined = PyString::new(customer_order_key_value.py(), "|").call_method1(
        "join",
        ((
            customer_order_key_value,
            approved_script_digest,
            timeline_digest,
            media_manifest_digest,
            render_policy_digest,
        ),),
    )?;
    sha256_hex(&joined)
}
#[pyfunction]
fn validate_no_extra(
    obj: &Bound<'_, PyAny>,
    required: &Bound<'_, PyAny>,
    allowed: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let py = obj.py();
    let keys = py.get_type::<PySet>().call1((obj.call_method0("keys")?,))?;
    let builtins = py.import("builtins")?;
    let missing = required.sub(&keys)?;
    if missing.is_truthy()? {
        return Err(PyValueError::new_err(format!(
            "missing fields: {}",
            builtins.call_method1("sorted", (missing,))?
        )));
    }
    let extra = keys.sub(allowed)?;
    if extra.is_truthy()? {
        return Err(PyValueError::new_err(format!(
            "extra fields: {}",
            builtins.call_method1("sorted", (extra,))?
        )));
    }
    Ok(())
}
fn fields(obj: &Bound<'_, PyAny>, names: &[&str]) -> PyResult<()> {
    let fields = PySet::new(obj.py(), names)?;
    validate_no_extra(obj, &fields, &fields)
}
#[pyfunction]
fn validate_creative_order(obj: &Bound<'_, PyAny>) -> PyResult<()> {
    fields(obj, ORDER_FIELDS)?;
    let versions = obj
        .py()
        .import("hiob_contracts.overnight_first_customer_v1")?
        .getattr("CONTRACT_VERSIONS")?;
    if !obj
        .get_item("contract_version")?
        .eq(versions.get_item("CreativeOrder")?)?
    {
        return Err(PyValueError::new_err("bad contract_version"));
    }
    let ws = obj.get_item("workspace_id")?;
    if !ws.is_truthy()? {
        return Err(PyValueError::new_err("workspace_id required"));
    }
    let expected = customer_order_key(
        &ws,
        &obj.get_item("customer_external_order_id")?,
        &obj.get_item("canonical_order_digest")?,
    )?;
    if !obj.get_item("customer_order_key")?.eq(expected)? {
        return Err(PyValueError::new_err("customer_order_key mismatch"));
    }
    Ok(())
}
#[pyfunction]
fn validate_verified_render_receipt(obj: &Bound<'_, PyAny>) -> PyResult<()> {
    fields(obj, RECEIPT_FIELDS)?;
    if !obj.get_item("qa_verdict")?.eq("PASS")? {
        return Err(PyValueError::new_err("qa_verdict must be PASS"));
    }
    if !obj.call_method1("get", ("output_sha256",))?.is_truthy()?
        || obj.get_item("output_sha256")?.str()?.len()? != 64
    {
        return Err(PyValueError::new_err("output_sha256 required"));
    }
    Ok(())
}
#[pyfunction]
fn serialize_equal(a: &Bound<'_, PyAny>, b: &Bound<'_, PyAny>) -> PyResult<bool> {
    Ok(_canon(a)?.as_bytes() == _canon(b)?.as_bytes())
}
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let versions = PyDict::new(m.py());
    for name in [
        "CreativeOrder",
        "ApprovalReceipt",
        "EditorApprovalReceipt",
        "PaidEffectAttempt",
        "VerifiedRenderReceipt",
        "DeliveryOutboxEvent",
    ] {
        versions.set_item(name, format!("{name}.v1"))?
    }
    m.add("CONTRACT_VERSIONS", versions)?;
    m.add_function(wrap_pyfunction!(_canon, m)?)?;
    m.add_function(wrap_pyfunction!(sha256_hex, m)?)?;
    m.add_function(wrap_pyfunction!(customer_order_key, m)?)?;
    m.add_function(wrap_pyfunction!(effect_key, m)?)?;
    m.add_function(wrap_pyfunction!(editor_approval_digest, m)?)?;
    m.add_function(wrap_pyfunction!(validate_no_extra, m)?)?;
    m.add_function(wrap_pyfunction!(validate_creative_order, m)?)?;
    m.add_function(wrap_pyfunction!(validate_verified_render_receipt, m)?)?;
    m.add_function(wrap_pyfunction!(serialize_equal, m)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approval_effect_and_render_receipts_keep_their_wire_contracts() -> PyResult<()> {
        Python::initialize();
        Python::attach(|py| {
            let m = py.import("hiob_contracts.overnight_first_customer_v1")?;
            let order_key = m.getattr("customer_order_key")?;
            let a = order_key.call1(("ws1", "EXT-1", "digestA"))?;
            assert!(a.eq(order_key.call1(("ws1", "EXT-1", "digestA"))?)?);
            assert!(!a.eq(order_key.call1(("ws1", "EXT-1", "digestB"))?)?);
            let effect = m.getattr("effect_key")?;
            let a = effect.call1(("order1", "scriptA", "image", "slot0"))?;
            assert!(a.eq(effect.call1(("order1", "scriptA", "image", "slot0"))?)?);
            assert!(!a.eq(effect.call1(("order1", "scriptB", "image", "slot0"))?)?);
            assert!(!a.extract::<String>()?.contains("run"));
            assert_eq!(
                m.call_method1("editor_approval_digest", ("o", "s", "t", "m", "p"))?
                    .len()?,
                64
            );
            let json = py.import("json")?;
            let fixture =
                json.call_method1("loads", (include_str!("../tests/native/overnight.json"),))?;
            let order = fixture.get_item("order")?;
            m.call_method1("validate_creative_order", (&order,))?;
            order.set_item("extra", 1)?;
            assert!(m
                .call_method1("validate_creative_order", (&order,))
                .unwrap_err()
                .to_string()
                .contains("extra"));
            order.del_item("extra")?;
            order.del_item("workspace_id")?;
            assert!(m
                .call_method1("validate_creative_order", (&order,))
                .unwrap_err()
                .to_string()
                .contains("missing"));
            let receipt = fixture.get_item("base")?;
            m.call_method1("validate_verified_render_receipt", (&receipt,))?;
            for (key, value, expected) in [
                ("qa_verdict", "FAIL", "PASS"),
                ("output_sha256", "short", "output_sha256"),
            ] {
                receipt.set_item(key, value)?;
                assert!(m
                    .call_method1("validate_verified_render_receipt", (&receipt,))
                    .unwrap_err()
                    .to_string()
                    .contains(expected));
                receipt.set_item("qa_verdict", "PASS")?;
            }
            let left = json.call_method1("loads", (r#"{"x":1,"y":2}"#,))?;
            let right = json.call_method1("loads", (r#"{"y":2,"x":1}"#,))?;
            assert!(m
                .call_method1("serialize_equal", (left, right))?
                .is_truthy()?);
            Ok(())
        })
    }
}
