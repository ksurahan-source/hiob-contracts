use crate::classes::instance_method;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PySet, PyString, PyTuple};
type Obj<'p> = Bound<'p, PyAny>;
const PROGRESS: &str = "hiob_contracts.reels_factory_progress_v1";
const FAILURE: &str = "hiob_contracts.reels_factory_failure_v1";
const NARRATION: &str = "hiob_contracts.ares_narration_document_v1";
const PROVENANCE: &str = "hiob_contracts.provenance";
use crate::typed_fields::{imports, model, schema};
fn receipt_digest<'p>(value: &Obj<'p>, module: &str) -> PyResult<Obj<'p>> {
    let py = value.py();
    let m = py.import(module)?;
    let data = if value.is_instance(&m.getattr("BaseModel")?)? {
        let kw = PyDict::new(py);
        kw.set_item("mode", "json")?;
        value.call_method("model_dump", (), Some(&kw))?
    } else {
        py.get_type::<PyDict>().call1((value,))?
    };
    data.call_method1("pop", ("receipt_digest", py.None()))?;
    m.call_method1("canonical_contract_digest_v1", (data,))
}
#[pyfunction]
fn derive_reels_factory_progress_receipt_digest_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    receipt_digest(value, PROGRESS)
}
#[pyfunction]
fn derive_reels_factory_failure_receipt_digest_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    receipt_digest(value, FAILURE)
}
fn check_receipt<'p>(obj: &Obj<'p>, module: &str, derive: &str, error: &str) -> PyResult<Obj<'p>> {
    if !obj
        .getattr("receipt_digest")?
        .eq(obj.py().import(module)?.call_method1(derive, (obj,))?)?
    {
        return Err(PyValueError::new_err(error.to_owned()));
    }
    Ok(obj.clone())
}
#[pyfunction]
fn progress_check<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    check_receipt(
        obj,
        PROGRESS,
        "derive_reels_factory_progress_receipt_digest_v1",
        "receipt_digest does not match progress payload",
    )
}
#[pyfunction]
fn failure_check<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    if obj.getattr("revision")?.lt(1)? {
        return Err(PyValueError::new_err("revision must be positive"));
    }
    check_receipt(
        obj,
        FAILURE,
        "derive_reels_factory_failure_receipt_digest_v1",
        "receipt_digest does not match failure payload",
    )
}
fn receipt_imports(m: &Bound<'_, PyModule>) -> PyResult<()> {
    imports(m, "typing", &["Any", "Literal", "Mapping"])?;
    imports(m, "pydantic", &["BaseModel", "model_validator"])?;
    imports(
        m,
        "hiob_contracts.ares_script_revision_v1",
        &[
            "DigestStr",
            "NonBlankStr",
            "UuidStr",
            "canonical_contract_digest_v1",
        ],
    )
}
pub fn progress(m: &Bound<'_, PyModule>) -> PyResult<()> {
    receipt_imports(m)?;
    imports(m, "pydantic", &["ConfigDict", "Field"])?;
    let specs = schema(m, include_str!("schema/reels_factory_progress_v1.json"))?;
    for name in [
        "ReelsFactoryProviderAttemptsV1",
        "ReelsFactoryProviderAttemptsV2",
    ] {
        model(m, &specs, name, None, None)?;
    }
    m.add_function(wrap_pyfunction!(
        derive_reels_factory_progress_receipt_digest_v1,
        m
    )?)?;
    for name in [
        "ReelsFactoryProgressReceiptV1",
        "ReelsFactoryProgressReceiptV2",
    ] {
        model(
            m,
            &specs,
            name,
            Some((
                "_digest_matches_payload",
                wrap_pyfunction!(progress_check, m)?,
            )),
            None,
        )?;
    }
    Ok(())
}
pub fn failure(m: &Bound<'_, PyModule>) -> PyResult<()> {
    receipt_imports(m)?;
    imports(
        m,
        PROGRESS,
        &[
            "ReelsFactoryProviderAttemptsV1",
            "ReelsFactoryProviderAttemptsV2",
            "_STRICT_FROZEN",
        ],
    )?;
    let specs = schema(m, include_str!("schema/reels_factory_failure_v1.json"))?;
    m.add_function(wrap_pyfunction!(
        derive_reels_factory_failure_receipt_digest_v1,
        m
    )?)?;
    for name in [
        "ReelsFactoryFailureReceiptV1",
        "ReelsFactoryFailureReceiptV2",
    ] {
        model(
            m,
            &specs,
            name,
            Some((
                "_bind_terminal_payload",
                wrap_pyfunction!(failure_check, m)?,
            )),
            None,
        )?;
    }
    Ok(())
}
#[pyfunction]
fn freeze_segments<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    if !value.is_instance_of::<PyList>() && !value.is_instance_of::<PyTuple>() {
        return Err(PyValueError::new_err(
            "narration segments must be an ordered array",
        ));
    }
    value.py().get_type::<PyTuple>().call1((value,))
}
#[pyfunction]
fn bind_selection<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let m = py.import(NARRATION)?;
    let segments = obj.getattr("segments")?;
    let mut source_indices = Vec::new();
    let atoms = PySet::empty(py)?;
    let parts = PyList::empty(py);
    for (i, s) in segments.try_iter()?.enumerate() {
        let s = s?;
        if !s.getattr("segment_index")?.eq(i)? {
            return Err(PyValueError::new_err(
                "narration segment indices must be consecutive",
            ));
        }
        source_indices.push(s.getattr("source_beat_index")?.extract::<usize>()?);
        atoms.add(s.getattr("source_atom_id")?)?;
        parts.append(s.getattr("text")?)?;
    }
    if source_indices.first() != Some(&0) || source_indices.windows(2).any(|x| x[0] >= x[1]) {
        return Err(PyValueError::new_err(
            "source indices must retain the first hook and strictly increase",
        ));
    }
    if atoms.len() != segments.len()? {
        return Err(PyValueError::new_err(
            "narration source atoms must not repeat",
        ));
    }
    if py
        .import("builtins")?
        .call_method1("set", (&parts,))?
        .len()?
        != segments.len()?
    {
        return Err(PyValueError::new_err("narration text must not repeat"));
    }
    let text = obj.getattr("text")?;
    if !text.eq(PyString::new(py, " ").call_method1("join", (parts,))?)? {
        return Err(PyValueError::new_err(
            "narration text must exactly join the selected segments",
        ));
    }
    let d = PyDict::new(py);
    d.set_item("text", text)?;
    if !obj
        .getattr("text_digest")?
        .eq(m.call_method1("canonical_contract_digest_v1", (d,))?)?
    {
        return Err(PyValueError::new_err("narration text digest mismatch"));
    }
    let kw = PyDict::new(py);
    kw.set_item("exclude", PySet::new(py, ["document_digest"])?)?;
    if !obj.getattr("document_digest")?.eq(m.call_method(
        "canonical_contract_digest_v1",
        (obj,),
        Some(&kw),
    )?)? {
        return Err(PyValueError::new_err("narration document digest mismatch"));
    }
    Ok(obj.clone())
}
pub fn narration(m: &Bound<'_, PyModule>) -> PyResult<()> {
    imports(m, "typing", &["Annotated", "Literal"])?;
    imports(
        m,
        "pydantic",
        &[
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
        "hiob_contracts.ares_script_revision_v1",
        &["DigestStr", "canonical_contract_digest_v1"],
    )?;
    let specs = schema(m, include_str!("schema/ares_narration_document_v1.json"))?;
    model(m, &specs, "AresNarrationSegmentV1", None, None)?;
    model(
        m,
        &specs,
        "AresNarrationDocumentV1",
        Some(("bind_selection", wrap_pyfunction!(bind_selection, m)?)),
        Some((
            "freeze_segments",
            "segments",
            "before",
            wrap_pyfunction!(freeze_segments, m)?,
        )),
    )?;
    Ok(())
}

fn cleaned<'p>(value: &Obj<'p>, limit_quote: bool) -> PyResult<Obj<'p>> {
    let py = value.py();
    let text = if value.is_truthy()? {
        value.str()?
    } else {
        PyString::new(py, "")
    };
    let text = text.call_method0("strip")?;
    if limit_quote {
        text.get_item(py.import("builtins")?.call_method1("slice", (2000,))?)
    } else {
        Ok(text)
    }
}
#[pyfunction]
fn is_verified(obj: &Obj<'_>) -> PyResult<bool> {
    let prov = obj.getattr("provenance")?;
    Ok(!prov.is_none() && cleaned(&prov.getattr("source_url")?, false)?.is_truthy()?)
}
#[pyfunction]
fn provenance_from_dict<'p>(raw: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = raw.py();
    let typ = py.import(PROVENANCE)?.getattr("ClaimProvenance")?;
    if raw.is_instance(&typ)? {
        return Ok(raw.clone());
    }
    if !raw.is_instance_of::<PyDict>() {
        return Ok(py.None().into_bound(py));
    }
    let kw = PyDict::new(py);
    for (name, keys) in [
        ("source_url", &["source_url", "url"][..]),
        ("quote_span", &["quote_span", "quote", "span"][..]),
        ("observed_at", &["observed_at", "observed"][..]),
    ] {
        let mut value = py.None().into_bound(py);
        for &key in keys {
            value = raw.call_method1("get", (key,))?;
            if value.is_truthy()? {
                break;
            }
        }
        kw.set_item(name, cleaned(&value, name == "quote_span")?)?;
    }
    typ.call((), Some(&kw))
}
fn empty_string() -> Py<PyAny> {
    Python::attach(|py| PyString::new(py, "").into_any().unbind())
}
#[pyfunction(signature=(claim,*,source_url=empty_string(),quote_span=empty_string(),observed_at=empty_string(),provenance=None),text_signature="(claim, *, source_url='', quote_span='', observed_at='', provenance=None)")]
fn claim_with_provenance<'p>(
    claim: &Obj<'p>,
    source_url: Py<PyAny>,
    quote_span: Py<PyAny>,
    observed_at: Py<PyAny>,
    provenance: Option<&Obj<'p>>,
) -> PyResult<Obj<'p>> {
    let py = claim.py();
    let m = py.import(PROVENANCE)?;
    let mut prov = m.call_method1("provenance_from_dict", (provenance,))?;
    if prov.is_none()
        && (source_url.bind(py).is_truthy()?
            || quote_span.bind(py).is_truthy()?
            || observed_at.bind(py).is_truthy()?)
    {
        let kw = PyDict::new(py);
        for (name, value) in [
            ("source_url", source_url),
            ("quote_span", quote_span),
            ("observed_at", observed_at),
        ] {
            kw.set_item(name, cleaned(value.bind(py), name == "quote_span")?)?;
        }
        prov = m.getattr("ClaimProvenance")?.call((), Some(&kw))?;
    }
    let kw = PyDict::new(py);
    kw.set_item("claim", cleaned(claim, false)?)?;
    kw.set_item("provenance", prov)?;
    m.getattr("ProvenancedClaim")?.call((), Some(&kw))
}
#[pyfunction]
fn now_observed_at(py: Python<'_>) -> PyResult<Obj<'_>> {
    let m = py.import(PROVENANCE)?;
    let kw = PyDict::new(py);
    kw.set_item("microsecond", 0)?;
    m.getattr("datetime")?
        .call_method1("now", (m.getattr("timezone")?.getattr("utc")?,))?
        .call_method("replace", (), Some(&kw))?
        .call_method0("isoformat")?
        .call_method1("replace", ("+00:00", "Z"))
}
#[pyfunction]
fn provenance_to_dict<'p>(p: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = p.py();
    let d = PyDict::new(py);
    if p.is_none() {
        return Ok(d.into_any());
    }
    if p.is_instance(&py.import(PROVENANCE)?.getattr("ProvenancedClaim")?)? {
        d.set_item("claim", p.getattr("claim")?)?;
        let prov = p.getattr("provenance")?;
        if !prov.is_none() {
            d.set_item("provenance", prov.call_method0("model_dump")?)?;
        }
        return Ok(d.into_any());
    }
    p.call_method0("model_dump")
}
pub fn provenance(m: &Bound<'_, PyModule>) -> PyResult<()> {
    imports(m, "datetime", &["datetime", "timezone"])?;
    imports(m, "typing", &["Any", "Optional"])?;
    imports(m, "pydantic", &["BaseModel", "Field"])?;
    let specs = schema(m, include_str!("schema/provenance.json"))?;
    model(m, &specs, "ClaimProvenance", None, None)?;
    let cls = model(m, &specs, "ProvenancedClaim", None, None)?;
    cls.setattr(
        "is_verified",
        instance_method(
            m,
            "ProvenancedClaim",
            "is_verified",
            wrap_pyfunction!(is_verified, m)?.into_any(),
        )?,
    )?;
    m.add_function(wrap_pyfunction!(provenance_from_dict, m)?)?;
    m.add_function(wrap_pyfunction!(claim_with_provenance, m)?)?;
    m.add_function(wrap_pyfunction!(now_observed_at, m)?)?;
    m.add_function(wrap_pyfunction!(provenance_to_dict, m)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn provenance_and_nested_narration_are_preserved() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(PROVENANCE)?;
            let fields = PyDict::new(py);
            fields.set_item("source_url", " https://example.com/r ")?;
            fields.set_item("quote_span", "김서림 없이 한 시간")?;
            fields.set_item("observed_at", "2026-07-15T00:00:00Z")?;
            let claim = m.call_method("claim_with_provenance", ("김서림 방지",), Some(&fields))?;
            assert!(claim.call_method0("is_verified")?.is_truthy()?);
            let prov = claim.getattr("provenance")?;
            assert!(m.call_method1("provenance_from_dict", (&prov,))?.is(&prov));
            let data = m.call_method1("provenance_to_dict", (&claim,))?;
            assert_eq!(data.get_item("provenance")?.len()?, 3);
            assert!(data
                .get_item("provenance")?
                .get_item("source_url")?
                .eq("https://example.com/r")?);
            assert!(data
                .get_item("provenance")?
                .get_item("quote_span")?
                .eq("김서림 없이 한 시간")?);
            let bare = m.call_method1("claim_with_provenance", ("근거 없는 주장",))?;
            assert!(!bare.call_method0("is_verified")?.is_truthy()?);
            assert!(!m
                .call_method1("provenance_to_dict", (bare,))?
                .contains("provenance")?);
            assert!(m
                .call_method1("provenance_from_dict", (py.None(),))?
                .is_none());
            let fixtures = py.import("json")?.call_method1(
                "loads",
                (include_str!("../tests/native/reels-receipts.json"),),
            )?;
            for case in fixtures.try_iter()? {
                let case = case?;
                if !case.get_item("model")?.eq("AresNarrationDocumentV1")? {
                    continue;
                }
                let input = case.get_item("input")?;
                let model = py
                    .import(NARRATION)?
                    .getattr("AresNarrationDocumentV1")?
                    .call_method1("model_validate", (&input,))?;
                let first = model.getattr("segments")?.get_item(0)?;
                assert!(first.setattr("text", "changed").is_err());
                assert!(model.setattr("text", "changed").is_err());
                input
                    .get_item("segments")?
                    .get_item(0)?
                    .set_item("text", "mutated")?;
                assert!(first.getattr("text")?.eq("A clear hook.")?);
                return Ok(());
            }
            panic!("narration fixture missing")
        })
        .unwrap();
    }
}
