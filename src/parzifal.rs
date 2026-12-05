use crate::typed_fields::{
    field_method, imports, model, model_with_validators, schema, FieldMethod,
};
use pyo3::{
    exceptions::{PyKeyError, PyTypeError, PyValueError},
    prelude::*,
    types::{PyBool, PyDict, PyInt, PyString},
};
type Obj<'p> = Bound<'p, PyAny>;
const MODULE: &str = "hiob_contracts.parzifal_identity_authority_v1";
const DOCS: [&str; 3] = ["identity_lock", "master_sheet", "cast_sheets"];
#[pyfunction]
fn _canonical_text<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let v = value
        .py()
        .import(MODULE)?
        .call_method1("normalize_unicode_scalars", (value,))?
        .call_method0("strip")?;
    if !v.is_truthy()? {
        return Err(PyValueError::new_err("string must not be blank"));
    }
    Ok(v)
}
#[pyfunction]
fn _canonical_utc_offset_timestamp(value: &Obj<'_>) -> PyResult<String> {
    let m = value.py().import(MODULE)?;
    let text = _canonical_text(value)?.extract::<String>()?;
    let source = text
        .strip_suffix('Z')
        .map(|x| format!("{x}+00:00"))
        .unwrap_or(text);
    if m.getattr("_UTC_OFFSET_TIMESTAMP_RE")?
        .call_method1("fullmatch", (&source,))?
        .is_none()
    {
        return Err(PyValueError::new_err(
            "timestamp must be an ISO-8601 UTC value",
        ));
    }
    let dt = m
        .getattr("datetime")?
        .call_method1("fromisoformat", (source,))
        .map_err(|err| {
            if err.is_instance_of::<PyValueError>(value.py()) {
                let new = PyValueError::new_err("timestamp must be an ISO-8601 UTC value");
                new.set_cause(value.py(), Some(err));
                new
            } else {
                err
            }
        })?;
    dt.call_method1("astimezone", (m.getattr("timezone")?.getattr("utc")?,))?
        .call_method0("isoformat")?
        .extract()
}
#[pyfunction]
fn _mapping_data<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    if value.is_instance(&py.import(MODULE)?.getattr("BaseModel")?)? {
        let kw = PyDict::new(py);
        kw.set_item("mode", "json")?;
        value.call_method("model_dump", (), Some(&kw))
    } else {
        py.get_type::<PyDict>().call1((value,))
    }
}
#[pyfunction]
fn _record_digest_payload<'p>(value: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    let py = value.py();
    let m = py.import(MODULE)?;
    let raw = _mapping_data(value)?;
    let record = PyDict::new(py);
    for field in m.getattr("_RECORD_FIELDS")?.try_iter()? {
        let field = field?;
        let value = raw.get_item(&field).map_err(|err| {
            if err.is_instance_of::<PyKeyError>(py) {
                let exc = PyValueError::new_err(format!("record is missing {field}"));
                exc.set_cause(py, Some(err));
                exc
            } else {
                err
            }
        })?;
        record.set_item(field, value)?;
    }
    let record = record.as_any();
    let version = record.get_item("version")?;
    if version.is_instance_of::<PyBool>() || !version.is_instance_of::<PyInt>() || version.lt(1)? {
        return Err(PyValueError::new_err("version must be a positive integer"));
    }
    let status = record.get_item("status")?;
    if !pyo3::types::PySet::new(py, ["approved", "sealed"])?.contains(&status)? {
        return Err(PyValueError::new_err("status must be approved or sealed"));
    }
    let docs = PyDict::new(py);
    for f in DOCS {
        let raw = record.get_item(f)?;
        if !raw.is_instance(&m.getattr("Mapping")?)? {
            return Err(PyValueError::new_err(format!("{f} must be a JSON object")));
        }
        m.call_method1("_validate_json", (&raw, f))?;
        docs.set_item(f, m.call_method1("_json_value", (raw,))?)?;
    }
    let payload = PyDict::new(py);
    payload.set_item("contract_version", "ParzifalIdentityAuthorityRecord.v1")?;
    payload.set_item("id", _canonical_text(&record.get_item("id")?)?)?;
    payload.set_item("version", version)?;
    for f in ["workspace_id", "run_id"] {
        payload.set_item(f, _canonical_text(&record.get_item(f)?)?)?;
    }
    payload.set_item("status", status)?;
    payload.set_item(
        "emitted_at",
        _canonical_utc_offset_timestamp(&record.get_item("emitted_at")?)?,
    )?;
    for (k, v) in docs.iter() {
        payload.set_item(k, v)?;
    }
    Ok(payload)
}
#[pyfunction]
fn derive_parzifal_identity_authority_record_digest_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    value
        .py()
        .import(MODULE)?
        .call_method1("sha256_digest", (_record_digest_payload(value)?,))
}
#[pyfunction]
fn freeze_documents<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let m = value.py().import(MODULE)?;
    m.call_method1(
        "_validate_json",
        (value, "Parzifal identity authority record"),
    )?;
    let frozen = m.call_method1("_deep_freeze_json", (value,))?;
    if !frozen.is_instance(&m.getattr("Mapping")?)? {
        return Err(PyValueError::new_err(
            "identity authority document must be a JSON object",
        ));
    }
    Ok(frozen)
}
#[pyfunction]
fn serialize_documents<'p>(_obj: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = value
        .py()
        .import(MODULE)?
        .call_method1("_json_value", (value,))?;
    if !d.is_instance_of::<PyDict>() {
        return Err(PyTypeError::new_err(
            "identity authority document must serialize as an object",
        ));
    }
    Ok(d)
}
#[pyfunction]
fn bind_record<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    if obj
        .getattr("digest")?
        .ne(derive_parzifal_identity_authority_record_digest_v1(obj)?)?
    {
        return Err(PyValueError::new_err(
            "digest does not match Parzifal identity authority record",
        ));
    }
    Ok(obj.clone())
}
#[pyfunction]
fn _fully_sealed_identity_payload<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let t = value.py().import(MODULE)?.getattr("AresIdentitySealedV2")?;
    let sealed = if value.is_instance(&t)? {
        value.clone()
    } else {
        t.call_method1("model_validate", (value,))?
    };
    for speaker in sealed.getattr("speakers")?.try_iter()? {
        let s = speaker?;
        for f in ["face_id", "voice_id", "identity_binding_digest"] {
            if s.getattr(f)?.is_none() {
                return Err(PyValueError::new_err("sealed_payload speakers must include face_id, voice_id, and identity_binding_digest"));
            }
        }
    }
    Ok(sealed)
}
#[pyfunction]
fn derive_parzifal_identity_authority_material_payload_digest_v1<'p>(
    value: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let sealed = _fully_sealed_identity_payload(value)?;
    let kw = PyDict::new(value.py());
    kw.set_item("mode", "json")?;
    value.py().import(MODULE)?.call_method1(
        "sha256_digest",
        (sealed.call_method("model_dump", (), Some(&kw))?,),
    )
}
#[pyfunction]
fn require_speakers<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    _fully_sealed_identity_payload(value)
}
#[pyfunction]
fn bind_material<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let sealed = obj.getattr("sealed_payload")?;
    if obj
        .getattr("artifact_digest")?
        .ne(sealed.getattr("identity_lock_digest")?)?
    {
        return Err(PyValueError::new_err(
            "artifact_digest must equal sealed identity_lock_digest",
        ));
    }
    if obj
        .getattr("payload_digest")?
        .ne(derive_parzifal_identity_authority_material_payload_digest_v1(&sealed)?)?
    {
        return Err(PyValueError::new_err(
            "payload_digest does not match sealed_payload",
        ));
    }
    Ok(obj.clone())
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    imports(m, "datetime", &["datetime", "timezone"])?;
    imports(m, "typing", &["Any", "Annotated", "Literal", "Mapping"])?;
    imports(
        m,
        "pydantic",
        &[
            "AfterValidator",
            "BaseModel",
            "field_serializer",
            "field_validator",
            "model_validator",
        ],
    )?;
    imports(
        m,
        "hiob_contracts.ares_create_script_v2",
        &["AresIdentitySealedV2"],
    )?;
    imports(
        m,
        "hiob_contracts.ares_script_revision_v1",
        &[
            "DigestStr",
            "_FROZEN_STRICT",
            "_deep_freeze_json",
            "_json_value",
            "_validate_json",
        ],
    )?;
    imports(m, "hiob_contracts.character_lock_v1", &["PositiveVersion"])?;
    imports(
        m,
        "hiob_contracts.brand_scope",
        &["normalize_unicode_scalars"],
    )?;
    imports(m, "hiob_contracts.factory.digest", &["sha256_digest"])?;
    m.add(
        "_UTC_OFFSET_TIMESTAMP_RE",
        py.import("re")?.call_method1(
            "compile",
            (r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d{1,6})?\+00:00$",),
        )?,
    )?;
    m.add_function(wrap_pyfunction!(_canonical_text, m)?)?;
    m.add_function(wrap_pyfunction!(_canonical_utc_offset_timestamp, m)?)?;
    m.add_function(wrap_pyfunction!(_mapping_data, m)?)?;
    m.add_function(wrap_pyfunction!(_record_digest_payload, m)?)?;
    m.add_function(wrap_pyfunction!(
        derive_parzifal_identity_authority_record_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_parzifal_identity_authority_material_payload_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(_fully_sealed_identity_payload, m)?)?;
    for (alias, func) in [
        ("CanonicalText", "_canonical_text"),
        (
            "CanonicalUtcOffsetTimestamp",
            "_canonical_utc_offset_timestamp",
        ),
    ] {
        m.add(
            alias,
            m.getattr("Annotated")?.get_item((
                py.get_type::<PyString>(),
                m.call_method1("AfterValidator", (m.getattr(func)?,))?,
            ))?,
        )?;
    }
    let specs = schema(
        m,
        include_str!("schema/parzifal_identity_authority_v1.json"),
    )?;
    model(m, &specs, "ParzifalIdentityRecordRefV1", None, None)?;
    let class = "ParzifalIdentityAuthorityRecordV1";
    let validators = PyDict::new(py);
    field_method(
        m,
        class,
        &validators,
        "_freeze_documents",
        &DOCS,
        FieldMethod::Validate("after"),
        wrap_pyfunction!(freeze_documents, m)?,
    )?;
    field_method(
        m,
        class,
        &validators,
        "_serialize_documents",
        &DOCS,
        FieldMethod::Serialize,
        wrap_pyfunction!(serialize_documents, m)?,
    )?;
    model_with_validators(
        m,
        &specs,
        class,
        Some(("_bind_record_digest", wrap_pyfunction!(bind_record, m)?)),
        &validators,
    )?;
    model(
        m,
        &specs,
        "ParzifalIdentityAuthorityMaterialV1",
        Some(("_bind_material", wrap_pyfunction!(bind_material, m)?)),
        Some((
            "_require_fully_sealed_speakers",
            "sealed_payload",
            "after",
            wrap_pyfunction!(require_speakers, m)?,
        )),
    )?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identity_records_reject_unscoped_and_non_json_material() {
        Python::attach(|py|->PyResult<()>{
            let m=py.import(MODULE)?;let cases=py.import("json")?.call_method1("loads",(include_str!("../tests/native/parzifal-identity.json"),))?;
            let input=cases.get_item(0)?.get_item("input")?;
            let row=input.cast::<PyDict>()?;
            let derive=m.getattr("derive_parzifal_identity_authority_record_digest_v1")?;
            let missing=row.copy()?;missing.del_item("id")?;
            assert!(derive.call1((missing,)).unwrap_err().to_string().contains("missing id"));
            let bad=py.import("re")?.call_method1("compile",("not-json",))?;
            let obj=row.copy()?;let doc=PyDict::new(py);doc.set_item("nested",bad)?;obj.set_item("identity_lock",doc)?;
            assert!(derive.call1((obj,)).unwrap_err().to_string().contains("non-JSON"));
            let value=m.getattr("ParzifalIdentityAuthorityRecordV1")?.call_method1("model_validate",(&input,))?;
            assert!(value.getattr("identity_lock")?.set_item("new",true).is_err());
            let wrapper=cases.try_iter()?.filter_map(Result::ok).find(|item|item.get_item("model").and_then(|m|m.eq("ParzifalIdentityAuthorityMaterialV1")).unwrap_or(false)).unwrap();
            let sealed=wrapper.get_item("input")?.get_item("sealed_payload")?;
            let speaker=sealed.get_item("speakers")?.get_item(0)?;
            for f in ["face_id","voice_id","identity_binding_digest"]{speaker.del_item(f)?;}
            assert!(m.call_method1("derive_parzifal_identity_authority_material_payload_digest_v1",(sealed,)).unwrap_err().to_string().contains("sealed_payload speakers must include face_id, voice_id, and identity_binding_digest"));
            Ok(())
        }).unwrap()
    }
}
