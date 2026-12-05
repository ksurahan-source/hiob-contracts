use crate::classes::{instance_method, literal};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyCFunction, PyDict, PyTuple};
type Obj<'p> = Bound<'p, PyAny>;

fn dictionary<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = v.py();
    if v.is_instance(&py.import("pydantic")?.getattr("BaseModel")?)? {
        let opts = PyDict::new(py);
        opts.set_item("mode", "json")?;
        v.call_method("model_dump", (), Some(&opts))
    } else {
        py.get_type::<PyDict>().call1((v,))
    }
}
const ACCEPTED: &[&str] = &[
    "contract_version",
    "workspace_id",
    "brand_slug",
    "subject_id",
    "source_receipt_ref",
    "source_record_version",
    "state",
    "face_id",
    "voice_id",
];
const VOICE: &[&str] = &[
    "contract_version",
    "workspace_id",
    "run_id",
    "subject_id",
    "face_id",
    "voice_id",
    "identity_binding_digest",
    "voice_spec_digest",
];
fn import(m: &Bound<'_, PyModule>, path: &str, keys: &[&str]) -> PyResult<()> {
    let source = m.py().import(path)?;
    for &key in keys {
        m.add(key, source.getattr(key)?)?;
    }
    Ok(())
}
fn strict<'p>(py: Python<'p>) -> PyResult<Bound<'p, PyDict>> {
    let cfg = PyDict::new(py);
    cfg.set_item("extra", "forbid")?;
    cfg.set_item("frozen", true)?;
    cfg.set_item("strict", true)?;
    cfg.set_item("revalidate_instances", "always")?;
    Ok(cfg)
}
fn required<'p>(fields: &Bound<'p, PyDict>, key: &str, ty: Obj<'p>) -> PyResult<()> {
    fields.set_item(key, (ty, fields.py().Ellipsis()))
}
fn build<'p>(
    m: &Bound<'p, PyModule>,
    class: &str,
    doc: Option<&str>,
    fields: &Bound<'p, PyDict>,
    method: &str,
    validator: Bound<'p, PyCFunction>,
) -> PyResult<Obj<'p>> {
    let py = m.py();
    let pd = py.import("pydantic")?;
    let after = PyDict::new(py);
    after.set_item("mode", "after")?;
    let descriptor = instance_method(m, class, method, validator.into_any())?;
    let decorated = pd
        .call_method("model_validator", (), Some(&after))?
        .call1((descriptor,))?;
    let validators = PyDict::new(py);
    validators.set_item(method, decorated)?;
    fields.set_item("__module__", m.name()?)?;
    fields.set_item("__doc__", doc)?;
    fields.set_item("__config__", strict(py)?)?;
    fields.set_item("__validators__", validators)?;
    let model = pd.call_method("create_model", (class,), Some(fields))?;
    m.add(class, &model)?;
    Ok(model)
}
#[pyfunction]
fn _bind_success_to_artifact<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let ready = obj.getattr("status")?.eq("ready")?;
    let empty = obj.getattr("output_url")?.is_none();
    if ready && empty {
        return Err(PyValueError::new_err("ready requires output_url"));
    }
    if !ready && !empty {
        return Err(PyValueError::new_err("only ready may set output_url"));
    }
    Ok(obj.clone())
}
#[pyfunction]
fn is_success(obj: &Obj<'_>) -> PyResult<bool> {
    Ok(obj.getattr("status")?.eq("ready")? && !obj.getattr("output_url")?.is_none())
}
pub fn render(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let ty = py.import("typing")?;
    import(m, "typing", &["Annotated", "Literal"])?;
    import(
        m,
        "pydantic",
        &["BaseModel", "ConfigDict", "Field", "model_validator"],
    )?;
    let fields = PyDict::new(py);
    let str_type = py.import("builtins")?.getattr("str")?;
    let spec = PyDict::new(py);
    spec.set_item("strict", true)?;
    spec.set_item("pattern", r"^https://\S+$")?;
    let url = ty
        .getattr("Annotated")?
        .get_item((str_type, m.call_method("Field", (), Some(&spec))?))?;
    m.add("HttpsUrl", &url)?;
    required(
        &fields,
        "contract_version",
        literal(py, &["RenderPersistence.v1"])?,
    )?;
    required(
        &fields,
        "status",
        literal(py, &["pending", "rendering", "ready", "failed"])?,
    )?;
    fields.set_item(
        "output_url",
        (ty.getattr("Optional")?.get_item(&url)?, py.None()),
    )?;
    let class = "RenderPersistenceV1";
    let model = build(
        m,
        class,
        Some("Persisted render truth; provider transport states never leak through."),
        &fields,
        "_bind_success_to_artifact",
        wrap_pyfunction!(_bind_success_to_artifact, m)?,
    )?;
    let prop = instance_method(
        m,
        class,
        "is_success",
        wrap_pyfunction!(is_success, m)?.into_any(),
    )?;
    model.setattr(
        "is_success",
        py.import("builtins")?.call_method1("property", (prop,))?,
    )?;
    m.add("__all__", vec![class])?;
    Ok(())
}
#[pyfunction]
fn derive_accepted_identity_receipt_digest_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    let m = py.import("hiob_contracts.accepted_identity_receipt_v1")?;
    let data = dictionary(value)?;
    let payload = PyDict::new(py);
    for key in m.getattr("_DIGEST_FIELDS")?.try_iter()? {
        let k = key?;
        payload.set_item(&k, data.get_item(&k)?)?;
    }
    payload.set_item(
        "brand_slug",
        m.call_method1(
            "canonical_brand_slug",
            (payload.as_any().get_item("brand_slug")?,),
        )?,
    )?;
    m.call_method1("sha256_digest", (payload,))
}
#[pyfunction]
fn _bind_identity<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let expected = obj
        .py()
        .import("hiob_contracts.accepted_identity_receipt_v1")?
        .call_method1("derive_accepted_identity_receipt_digest_v1", (obj,))?;
    if !obj.getattr("receipt_digest")?.eq(expected)? {
        return Err(PyValueError::new_err(
            "receipt_digest does not match accepted identity",
        ));
    }
    Ok(obj.clone())
}
pub fn accepted(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    import(m, "typing", &["Any", "Literal", "Mapping"])?;
    import(
        m,
        "pydantic",
        &["BaseModel", "ConfigDict", "model_validator"],
    )?;
    import(
        m,
        "hiob_contracts.ares_script_revision_v1",
        &["DigestStr", "NonBlankStr", "UuidStr"],
    )?;
    import(
        m,
        "hiob_contracts.brand_scope",
        &["CanonicalBrandSlug", "canonical_brand_slug"],
    )?;
    import(m, "hiob_contracts.character_lock_v1", &["PositiveVersion"])?;
    import(m, "hiob_contracts.factory.digest", &["sha256_digest"])?;
    m.add("_DIGEST_FIELDS", PyTuple::new(py, ACCEPTED)?)?;
    m.add_function(wrap_pyfunction!(
        derive_accepted_identity_receipt_digest_v1,
        m
    )?)?;
    let fields = PyDict::new(py);
    required(
        &fields,
        "contract_version",
        literal(py, &["AcceptedIdentityReceipt.v1"])?,
    )?;
    for (k, ty) in [
        ("workspace_id", "UuidStr"),
        ("brand_slug", "CanonicalBrandSlug"),
        ("subject_id", "NonBlankStr"),
        ("source_receipt_ref", "NonBlankStr"),
        ("source_record_version", "PositiveVersion"),
    ] {
        required(&fields, k, m.getattr(ty)?)?;
    }
    required(&fields, "state", literal(py, &["accepted"])?)?;
    for (k, t) in [
        ("face_id", "NonBlankStr"),
        ("voice_id", "NonBlankStr"),
        ("receipt_digest", "DigestStr"),
    ] {
        required(&fields, k, m.getattr(t)?)?;
    }
    build(
        m,
        "AcceptedIdentityReceiptV1",
        None,
        &fields,
        "_bind_identity",
        wrap_pyfunction!(_bind_identity, m)?,
    )?;
    m.add(
        "__all__",
        vec![
            "AcceptedIdentityReceiptV1",
            "derive_accepted_identity_receipt_digest_v1",
        ],
    )?;
    Ok(())
}
#[pyfunction]
fn derive_parzifal_voice_envelope_digest_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    let m = py.import("hiob_contracts.parzifal_voice_envelope_v1")?;
    let data = dictionary(value)?;
    let payload = PyDict::new(py);
    for key in m.getattr("_DIGEST_FIELDS")?.try_iter()? {
        let k = key?;
        if data.contains(&k)? {
            payload.set_item(&k, data.get_item(&k)?)?;
        }
    }
    m.call_method1("canonical_contract_digest_v1", (payload,))
}
#[pyfunction]
fn _digest_matches_content<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let m = py.import("hiob_contracts.parzifal_voice_envelope_v1")?;
    let kw = PyDict::new(py);
    for k in [
        "subject_id",
        "face_id",
        "voice_id",
        "identity_binding_digest",
    ] {
        kw.set_item(k, obj.getattr(k)?)?;
    }
    let errors = m.call_method("character_identity_binding_errors_v1", (), Some(&kw))?;
    if errors.is_truthy()? {
        return Err(PyValueError::new_err(errors.get_item(0)?.unbind()));
    }
    if !obj
        .getattr("envelope_digest")?
        .eq(m.call_method1("derive_parzifal_voice_envelope_digest_v1", (obj,))?)?
    {
        return Err(PyValueError::new_err(
            "envelope_digest does not match Parzifal voice envelope content",
        ));
    }
    Ok(obj.clone())
}
pub fn voice(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    import(m, "typing", &["Any", "Literal", "Mapping"])?;
    import(m, "pydantic", &["BaseModel", "model_validator"])?;
    import(
        m,
        "hiob_contracts.ares_script_revision_v1",
        &[
            "DigestStr",
            "NonBlankStr",
            "_FROZEN_STRICT",
            "canonical_contract_digest_v1",
        ],
    )?;
    import(
        m,
        "hiob_contracts.character_identity_v1",
        &["character_identity_binding_errors_v1"],
    )?;
    m.add("_DIGEST_FIELDS", PyTuple::new(py, VOICE)?)?;
    m.add_function(wrap_pyfunction!(
        derive_parzifal_voice_envelope_digest_v1,
        m
    )?)?;
    let fields = PyDict::new(py);
    required(
        &fields,
        "contract_version",
        literal(py, &["ParzifalVoiceEnvelope.v1"])?,
    )?;
    for k in [
        "workspace_id",
        "run_id",
        "subject_id",
        "face_id",
        "voice_id",
    ] {
        required(&fields, k, m.getattr("NonBlankStr")?)?;
    }
    for k in [
        "identity_binding_digest",
        "voice_spec_digest",
        "envelope_digest",
    ] {
        required(&fields, k, m.getattr("DigestStr")?)?;
    }
    build(
        m,
        "ParzifalVoiceEnvelopeV1",
        Some("One sealed character voice. No prompt, DB state, or provider authority."),
        &fields,
        "_digest_matches_content",
        wrap_pyfunction!(_digest_matches_content, m)?,
    )?;
    m.add(
        "__all__",
        vec![
            "ParzifalVoiceEnvelopeV1",
            "derive_parzifal_voice_envelope_digest_v1",
        ],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sealed_receipt_and_persisted_render_models_match_original_contracts() {
        Python::attach(|py| -> PyResult<()> {
            let cases = py.import("json")?.call_method1(
                "loads",
                (include_str!("../tests/native/receipt-models.json"),),
            )?;
            let sdk = py.import("hiob_contracts")?;
            let json_mode = PyDict::new(py);
            json_mode.set_item("mode", "json")?;
            for case in cases.try_iter()? {
                let case = case?.cast_into::<PyDict>()?;
                let fld = |k: &str| case.as_any().get_item(k);
                let c = sdk.getattr(fld("model")?.extract::<String>()?)?;
                let parsed = c.call_method1("model_validate", (fld("input")?,));
                if let Some(want) = case.get_item("errors")? {
                    let err = parsed.unwrap_err();
                    assert!(
                        err.is_instance(py, &py.import("pydantic")?.getattr("ValidationError")?)?
                    );
                    let got = err.value(py).call_method0("errors")?;
                    assert_eq!(got.len()?, want.len()?);
                    for i in 0..want.len()? {
                        let observed = got.get_item(i)?;
                        let expected = want.get_item(i)?;
                        for key in ["type", "msg"] {
                            assert!(
                                observed.get_item(key)?.eq(expected.get_item(key)?)?,
                                "{case}"
                            );
                        }
                        let loc = py
                            .get_type::<pyo3::types::PyList>()
                            .call1((observed.get_item("loc")?,))?;
                        assert!(loc.eq(expected.get_item("loc")?)?, "{case}");
                    }
                    continue;
                }
                let value = parsed?;
                assert!(
                    value
                        .call_method("model_dump", (), Some(&json_mode))?
                        .eq(fld("result")?)?,
                    "{case}"
                );
                if let Some(flag) = case.get_item("success")? {
                    assert!(value.getattr("is_success")?.eq(flag)?);
                }
                assert!(value.setattr("contract_version", "mutated").is_err());
            }
            Ok(())
        })
        .unwrap();
    }
}
