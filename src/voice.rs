use crate::typed_fields::{imports, model, schema};
use pyo3::{
    exceptions::PyValueError,
    prelude::*,
    types::{PyDict, PySet},
};
type Obj<'p> = Bound<'p, PyAny>;
const MODULE: &str = "hiob_contracts.orpheus_voice_materialization_v1";
#[pyfunction]
fn _as_json_dict<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    if value.is_instance(&py.import("pydantic")?.getattr("BaseModel")?)? {
        let kw = PyDict::new(py);
        kw.set_item("mode", "json")?;
        value.call_method("model_dump", (), Some(&kw))
    } else {
        py.get_type::<PyDict>().call1((value,))
    }
}
#[pyfunction]
fn _sealed_provider_voice_id<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    if value
        .py()
        .import(MODULE)?
        .getattr("_TYPECAST_PROVIDER_VOICE_ID")?
        .call_method1("fullmatch", (value,))?
        .is_none()
    {
        return Err(PyValueError::new_err(
            "voice_id must be a sealed provider identity",
        ));
    }
    Ok(value.clone())
}
#[pyfunction]
fn _bounded_source_text<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    if value.len()? > 200 {
        return Err(PyValueError::new_err(
            "source_text must be at most 200 Unicode characters",
        ));
    }
    if value.call_method1("encode", ("utf-8",))?.len()? > 600 {
        return Err(PyValueError::new_err(
            "source_text must be at most 600 UTF-8 bytes",
        ));
    }
    Ok(value.clone())
}
#[pyfunction]
fn receipt_matches<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let kw = PyDict::new(py);
    kw.set_item("exclude", PySet::new(py, ["receipt_digest"])?)?;
    let expected =
        py.import(MODULE)?
            .call_method("canonical_contract_digest_v1", (obj,), Some(&kw))?;
    if obj.getattr("receipt_digest")?.ne(expected)? {
        return Err(PyValueError::new_err(
            "receipt_digest does not match OrpheusVoiceReceipt.v1",
        ));
    }
    Ok(obj.clone())
}
#[pyfunction]
fn derive_orpheus_voice_materialization_input_digest_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let m = value.py().import(MODULE)?;
    let data = _as_json_dict(value)?;
    let picked = PyDict::new(value.py());
    for f in m.getattr("_INPUT_DIGEST_FIELDS")?.try_iter()? {
        let f = f?;
        if data.contains(&f)? {
            picked.set_item(&f, data.get_item(&f)?)?;
        }
    }
    m.call_method1("canonical_contract_digest_v1", (picked,))
}
#[pyfunction]
fn authority_matches<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let m = obj.py().import(MODULE)?;
    let r = obj.getattr("voice_receipt")?;
    let input = PyDict::new(obj.py());
    input.set_item("source_text", obj.getattr("source_text")?)?;
    if obj
        .getattr("source_text_digest")?
        .ne(m.call_method1("sha256_digest", (input,))?)?
    {
        return Err(PyValueError::new_err(
            "source_text_digest does not match exact source_text",
        ));
    }
    for f in ["workspace_id", "run_id", "beat_index"] {
        if r.getattr(f)?.ne(obj.getattr(f)?)? {
            return Err(PyValueError::new_err(
                "voice receipt scope or beat does not match materialization input",
            ));
        }
    }
    for (inner, outer, msg) in [
        (
            "voice_id",
            "voice_id",
            "voice_id does not match sealed Orpheus voice receipt",
        ),
        (
            "source_text_digest",
            "source_text_digest",
            "source_text_digest does not match Orpheus voice receipt",
        ),
        (
            "receipt_digest",
            "voice_receipt_digest",
            "voice_receipt_digest does not match Orpheus voice receipt",
        ),
    ] {
        if r.getattr(inner)?.ne(obj.getattr(outer)?)? {
            return Err(PyValueError::new_err(msg));
        }
    }
    if obj
        .getattr("input_digest")?
        .ne(derive_orpheus_voice_materialization_input_digest_v1(obj)?)?
    {
        return Err(PyValueError::new_err(
            "input_digest does not match voice materialization input",
        ));
    }
    Ok(obj.clone())
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    imports(m, "typing", &["Annotated", "Any", "Literal", "Mapping"])?;
    imports(
        m,
        "pydantic",
        &["AfterValidator", "BaseModel", "model_validator"],
    )?;
    imports(
        m,
        "hiob_contracts.ares_script_revision_v1",
        &[
            "DigestStr",
            "NonBlankStr",
            "NonNegativeInt",
            "_FROZEN_STRICT",
            "canonical_contract_digest_v1",
        ],
    )?;
    imports(m, "hiob_contracts.factory.digest", &["sha256_digest"])?;
    m.add("ORPHEUS_VOICE_SOURCE_TEXT_MAX_CHARS_V1", 200)?;
    m.add("ORPHEUS_VOICE_SOURCE_TEXT_MAX_UTF8_BYTES_V1", 600)?;
    m.add(
        "_TYPECAST_PROVIDER_VOICE_ID",
        py.import("re")?
            .call_method1("compile", (r"^(?:tc|uc)_[0-9a-f]{24}$",))?,
    )?;
    m.add_function(wrap_pyfunction!(_as_json_dict, m)?)?;
    m.add_function(wrap_pyfunction!(_sealed_provider_voice_id, m)?)?;
    m.add_function(wrap_pyfunction!(_bounded_source_text, m)?)?;
    m.add_function(wrap_pyfunction!(
        derive_orpheus_voice_materialization_input_digest_v1,
        m
    )?)?;
    for (alias, func) in [
        ("SealedProviderVoiceId", "_sealed_provider_voice_id"),
        ("BoundedVoiceSourceText", "_bounded_source_text"),
    ] {
        m.add(
            alias,
            m.getattr("Annotated")?.get_item((
                m.getattr("NonBlankStr")?,
                m.call_method1("AfterValidator", (m.getattr(func)?,))?,
            ))?,
        )?;
    }
    let specs = schema(
        m,
        include_str!("schema/orpheus_voice_materialization_v1.json"),
    )?;
    model(
        m,
        &specs,
        "_OrpheusVoiceReceiptV1",
        Some((
            "_receipt_digest_matches",
            wrap_pyfunction!(receipt_matches, m)?,
        )),
        None,
    )?;
    model(
        m,
        &specs,
        "OrpheusVoiceMaterializationInputV1",
        Some((
            "_authority_matches",
            wrap_pyfunction!(authority_matches, m)?,
        )),
        None,
    )?;
    Ok(())
}
