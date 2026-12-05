use crate::classes::instance_method;
use crate::typed_fields::{imports, model, schema};
use pyo3::exceptions::{PyKeyError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PySet, PyString, PyTuple};
type Obj<'p> = Bound<'p, PyAny>;
const ELEMENT: &str = "hiob_contracts.element_lock_v3";
const JANUS: &str = "hiob_contracts.janus_story_product_record_v4";

#[pyfunction]
fn reject_url_id<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    let kw = PyDict::new(py);
    kw.set_item("trim", true)?;
    if py
        .import(ELEMENT)?
        .call_method(
            "starts_with_forbidden_artifact_reference",
            (value,),
            Some(&kw),
        )?
        .is_truthy()?
    {
        return Err(PyValueError::new_err(
            "artifact_id must be an opaque server id, not a URL",
        ));
    }
    Ok(value.clone())
}
#[pyfunction]
fn artifact_check<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.py().import(ELEMENT)?.call_method1(
        "assert_digest",
        (obj.getattr("sha256")?, "element_artifact.sha256"),
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn _contains_url(value: &Obj<'_>) -> PyResult<bool> {
    let m = value.py().import(ELEMENT)?;
    if let Ok(d) = value.cast::<PyDict>() {
        for (k, v) in d.iter() {
            if k.str()?.call_method0("lower")?.contains("url")?
                || m.call_method1("_contains_url", (v,))?.is_truthy()?
            {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    if value.is_instance_of::<PyList>() || value.is_instance_of::<PyTuple>() {
        for v in value.try_iter()? {
            if m.call_method1("_contains_url", (v?,))?.is_truthy()? {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    Ok(value.is_instance_of::<PyString>()
        && m.call_method1("starts_with_web_url", (value,))?
            .is_truthy()?)
}
fn json_dump<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(v.py());
    kw.set_item("mode", "json")?;
    v.call_method("model_dump", (), Some(&kw))
}
fn unsealed<'p>(obj: &Obj<'p>, key: &str) -> PyResult<Bound<'p, PyDict>> {
    let data = json_dump(obj)?.cast_into::<PyDict>()?;
    data.del_item(key)?;
    Ok(data)
}
fn seal<'p>(
    cls: &Obj<'p>,
    m: &Bound<'p, PyModule>,
    kw: &Bound<'p, PyDict>,
    key: &str,
) -> PyResult<Obj<'p>> {
    kw.set_item(key, m.call_method1("sha256_digest", ("draft",))?)?;
    let draft = cls.call_method("model_construct", (), Some(kw))?;
    let data = unsealed(&draft, key)?;
    data.set_item(key, m.call_method1("sha256_digest", (&data,))?)?;
    cls.call((), Some(&data))
}
#[pyfunction(signature=(cls,**values))]
fn build_request<'p>(cls: &Obj<'p>, values: Option<&Bound<'p, PyDict>>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let m = py.import(ELEMENT)?;
    let kw = values.cloned().unwrap_or_else(|| PyDict::new(py)).copy()?;
    let refs = kw
        .as_any()
        .call_method1("get", ("source_refs", PyTuple::empty(py)))?;
    let typ = m.getattr("ElementArtifactRefV1")?;
    let mut out = vec![];
    for r in refs.try_iter()? {
        let r = r?;
        out.push(if r.is_instance(&typ)? {
            r
        } else {
            typ.call_method1("model_validate", (r,))?
        });
    }
    kw.set_item("source_refs", PyTuple::new(py, out)?)?;
    if kw.contains("request_digest")? {
        return Err(PyTypeError::new_err("pydantic.main.BaseModel.model_construct() got multiple values for keyword argument 'request_digest'"));
    }
    seal(cls, &m, &kw, "request_digest")
}
#[pyfunction(signature=(cls,**values))]
fn build_package<'p>(cls: &Obj<'p>, values: Option<&Bound<'p, PyDict>>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let m = py.import(ELEMENT)?;
    let kw = values.cloned().unwrap_or_else(|| PyDict::new(py)).copy()?;
    let typ = m.getattr("ElementArtifactRefV1")?;
    if let Some(art) = kw.get_item("character_sheet_ref")? {
        if !art.is_none() && !art.is_instance(&typ)? {
            kw.set_item(
                "character_sheet_ref",
                typ.call_method1("model_validate", (art,))?,
            )?;
        }
    }
    seal(cls, &m, &kw, "lock_digest")
}
fn check_seal<'p>(obj: &Obj<'p>, key: &str, msg: &str) -> PyResult<Obj<'p>> {
    if !obj.getattr(key)?.eq(obj
        .py()
        .import(ELEMENT)?
        .call_method1("sha256_digest", (unsealed(obj, key)?,))?)?
    {
        return Err(PyValueError::new_err(msg.to_owned()));
    }
    Ok(obj.clone())
}
#[pyfunction]
fn request_check<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let m = py.import(ELEMENT)?;
    m.call_method1(
        "assert_digest",
        (obj.getattr("paid_policy_digest")?, "paid_policy_digest"),
    )?;
    if m.call_method1("_contains_url", (obj.getattr("identity_spec")?,))?
        .is_truthy()?
    {
        return Err(PyValueError::new_err("identity_spec must not contain URLs"));
    }
    let refs = obj.getattr("source_refs")?;
    let ids = PySet::empty(py)?;
    let mut invalid = false;
    for r in refs.try_iter()? {
        let r = r?;
        ids.add(r.getattr("artifact_id")?)?;
        invalid |= !r.getattr("role")?.eq("source")?;
    }
    if ids.len() != refs.len()? {
        return Err(PyValueError::new_err(
            "source_refs contains duplicate artifact_id",
        ));
    }
    if invalid {
        return Err(PyValueError::new_err("source_refs must use role=source"));
    }
    check_seal(
        obj,
        "request_digest",
        "request_digest does not match request",
    )
}
#[pyfunction]
fn package_check<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let status = obj.getattr("status")?;
    let ready = status.eq("ready")?;
    if ready || status.eq("review")? {
        let art = obj.getattr("character_sheet_ref")?;
        if art.is_none() {
            return Err(PyValueError::new_err("character_sheet_ref is required"));
        }
        if !art.getattr("role")?.eq("character_sheet")? {
            return Err(PyValueError::new_err(
                "character_sheet_ref must use role=character_sheet",
            ));
        }
        if obj.getattr("provider_receipt_digest")?.is_none() {
            return Err(PyValueError::new_err("provider_receipt_digest is required"));
        }
    }
    if ready {
        let approver = obj.getattr("approved_by")?;
        if !approver.is_truthy()? || !approver.str()?.call_method0("strip")?.is_truthy()? {
            return Err(PyValueError::new_err("approved_by is required when ready"));
        }
        if obj.getattr("version")?.lt(2)? {
            return Err(PyValueError::new_err("ready package must be a new version"));
        }
    }
    check_seal(obj, "lock_digest", "lock_digest does not match package")
}
pub fn element(m: &Bound<'_, PyModule>) -> PyResult<()> {
    imports(m, "typing", &["Any", "Literal"])?;
    imports(
        m,
        "pydantic",
        &["BaseModel", "Field", "model_validator", "field_validator"],
    )?;
    imports(
        m,
        "hiob_contracts.factory.digest",
        &["Digest", "assert_digest", "sha256_digest"],
    )?;
    imports(
        m,
        "hiob_contracts.url_policy",
        &[
            "starts_with_forbidden_artifact_reference",
            "starts_with_web_url",
        ],
    )?;
    let specs = schema(m, include_str!("schema/element_lock_v3.json"))?;
    m.add_function(wrap_pyfunction!(_contains_url, m)?)?;
    model(
        m,
        &specs,
        "ElementArtifactRefV1",
        Some(("_check_digest", wrap_pyfunction!(artifact_check, m)?)),
        Some((
            "_reject_url_id",
            "artifact_id",
            "after",
            wrap_pyfunction!(reject_url_id, m)?,
        )),
    )?;
    for (class, check, build) in [
        (
            "CreateElementLockRequestV1",
            wrap_pyfunction!(request_check, m)?,
            wrap_pyfunction!(build_request, m)?,
        ),
        (
            "ElementLockPackageV1",
            wrap_pyfunction!(package_check, m)?,
            wrap_pyfunction!(build_package, m)?,
        ),
    ] {
        let c = model(m, &specs, class, Some(("_check", check)), None)?;
        let descriptor = instance_method(m, class, "build", build.into_any())?;
        c.setattr(
            "build",
            m.py()
                .import("builtins")?
                .call_method1("classmethod", (descriptor,))?,
        )?;
    }
    Ok(())
}
#[pyfunction]
fn _as_json_mapping<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    if value.is_instance(&value.py().import(JANUS)?.getattr("BaseModel")?)? {
        json_dump(value)
    } else {
        value.py().get_type::<PyDict>().call1((value,))
    }
}
#[pyfunction]
fn janus_story_product_record_digest_v4<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    let m = py.import(JANUS)?;
    let data = m.call_method1("_as_json_mapping", (value,))?;
    let payload = PyDict::new(py);
    for f in m.getattr("_RECORD_DIGEST_FIELDS")?.try_iter()? {
        let f = f?;
        match data.get_item(&f) {
            Ok(v) => payload.set_item(f, v)?,
            Err(e) if e.is_instance_of::<PyKeyError>(py) => {
                let exc = PyValueError::new_err("V4 product record digest subject is incomplete");
                exc.set_cause(py, Some(e));
                return Err(exc);
            }
            Err(e) => return Err(e),
        }
    }
    let date = m.getattr("_AWARE_DATETIME")?.call_method1(
        "validate_python",
        (payload.as_any().get_item("recorded_at")?,),
    )?;
    payload.set_item(
        "recorded_at",
        date.call_method1("astimezone", (m.getattr("timezone")?.getattr("utc")?,))?
            .call_method0("isoformat")?,
    )?;
    m.call_method1("canonical_contract_digest_v1", (payload,))
}
#[pyfunction]
fn parse_time<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    value
        .py()
        .import(JANUS)?
        .getattr("_AWARE_DATETIME")?
        .call_method1("validate_python", (value,))
}
#[pyfunction]
fn record_check<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    for key in [
        "studio_intake_receipt_ref",
        "catalog_snapshot_ref",
        "thumbnail_content_binding_ref",
        "verified_source_material_receipt_ref",
    ] {
        let r = obj.getattr(key)?;
        for k in [
            "workspace_id",
            "run_id",
            "brand_slug",
            "listing_slug",
            "listing_id",
        ] {
            if !r.getattr(k)?.eq(obj.getattr(k)?)? {
                return Err(PyValueError::new_err(
                    "evidence reference scope must match product record",
                ));
            }
        }
    }
    if !obj.getattr("record_digest")?.eq(obj
        .py()
        .import(JANUS)?
        .call_method1("janus_story_product_record_digest_v4", (obj,))?)?
    {
        return Err(PyValueError::new_err(
            "record_digest must bind the V4 product record",
        ));
    }
    Ok(obj.clone())
}
#[pyfunction(signature=(*,record,record_ref))]
fn assert_janus_story_product_record_ref_matches_v4(
    record: &Obj<'_>,
    record_ref: &Obj<'_>,
) -> PyResult<()> {
    for key in record
        .py()
        .import(JANUS)?
        .getattr("_RECORD_REF_MATCH_FIELDS")?
        .try_iter()?
    {
        let k = key?.extract::<String>()?;
        if !record.getattr(&k)?.eq(record_ref.getattr(k)?)? {
            return Err(PyValueError::new_err(
                "V4 product record conflicts with its exact record_ref",
            ));
        }
    }
    Ok(())
}
pub fn record(m: &Bound<'_, PyModule>) -> PyResult<()> {
    imports(m, "collections.abc", &["Mapping"])?;
    imports(m, "datetime", &["timezone"])?;
    imports(m, "typing", &["Any", "Literal"])?;
    imports(
        m,
        "pydantic",
        &[
            "AwareDatetime",
            "BaseModel",
            "Field",
            "TypeAdapter",
            "field_validator",
            "model_validator",
        ],
    )?;
    imports(
        m,
        "hiob_contracts.ares_script_revision_v1",
        &[
            "DigestStr",
            "NonBlankStr",
            "_FROZEN_STRICT",
            "canonical_contract_digest_v1",
        ],
    )?;
    let specs = schema(m, include_str!("schema/janus_story_product_record_v4.json"))?;
    m.add(
        "_AWARE_DATETIME",
        m.call_method1("TypeAdapter", (m.getattr("AwareDatetime")?,))?,
    )?;
    m.add_function(wrap_pyfunction!(_as_json_mapping, m)?)?;
    m.add_function(wrap_pyfunction!(janus_story_product_record_digest_v4, m)?)?;
    m.add_function(wrap_pyfunction!(
        assert_janus_story_product_record_ref_matches_v4,
        m
    )?)?;
    for name in [
        "JanusStoryProductScopeV4",
        "_JanusStoryProductEvidenceRefV4",
        "StudioIntakeReceiptRefV4",
        "CatalogSnapshotRefV4",
        "ThumbnailContentBindingRefV4",
        "VerifiedSourceMaterialReceiptRefV4",
    ] {
        model(m, &specs, name, None, None)?;
    }
    model(
        m,
        &specs,
        "JanusStoryProductRecordV4",
        Some(("_bind_scope_and_digest", wrap_pyfunction!(record_check, m)?)),
        Some((
            "_parse_recorded_at",
            "recorded_at",
            "before",
            wrap_pyfunction!(parse_time, m)?,
        )),
    )?;
    model(m, &specs, "JanusStoryProductRecordRefV4", None, None)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn durable_product_reference_must_match_each_scope_field() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(JANUS)?;
            let cases = py
                .import("json")?
                .call_method1("loads", (include_str!("../tests/native/evidence.json"),))?;
            for c in cases.try_iter()? {
                let c = c?;
                if !c.get_item("model")?.eq("JanusStoryProductRecordV4")? {
                    continue;
                }
                let data = c.get_item("input")?;
                let record = m
                    .getattr("JanusStoryProductRecordV4")?
                    .call_method1("model_validate", (&data,))?;
                assert!(record.setattr("evidence_status", "unapproved").is_err());
                let refkw = PyDict::new(py);
                let keys = m.getattr("_RECORD_REF_MATCH_FIELDS")?;
                for key in keys.try_iter()? {
                    let k = key?.extract::<String>()?;
                    refkw.set_item(&k, record.getattr(&k)?)?;
                }
                let refe = m
                    .getattr("JanusStoryProductRecordRefV4")?
                    .call((), Some(&refkw))?;
                assert!(refe.setattr("record_id", "other").is_err());
                let kw = PyDict::new(py);
                kw.set_item("record", &record)?;
                kw.set_item("record_ref", &refe)?;
                m.call_method(
                    "assert_janus_story_product_record_ref_matches_v4",
                    (),
                    Some(&kw),
                )?;
                for key in keys.try_iter()? {
                    let k = key?.extract::<String>()?;
                    let bad = refkw.copy()?;
                    bad.set_item(&k, "other")?;
                    let obj = py
                        .import("types")?
                        .getattr("SimpleNamespace")?
                        .call((), Some(&bad))?;
                    kw.set_item("record_ref", obj)?;
                    assert!(m
                        .call_method(
                            "assert_janus_story_product_record_ref_matches_v4",
                            (),
                            Some(&kw)
                        )
                        .unwrap_err()
                        .is_instance_of::<PyValueError>(py));
                }
                return Ok(());
            }
            panic!("missing valid product-record case")
        })
        .unwrap();
    }
}
