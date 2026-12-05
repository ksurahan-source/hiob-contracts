use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyTuple};

fn scheme(value: &Bound<'_, PyAny>, trim: bool, embedded: bool) -> PyResult<bool> {
    let text = if trim {
        value.call_method0("strip")?
    } else {
        value.clone()
    };
    let folded = text.call_method0("casefold")?;
    let parts = folded.call_method1("partition", (":",))?;
    if !parts.get_item(1)?.is_truthy()? {
        return Ok(false);
    }
    let name = parts.get_item(0)?;
    if embedded && (name.eq("data")? || name.eq("file")?) {
        return Ok(true);
    }
    Ok((name.eq("http")? || name.eq("https")?)
        && parts
            .get_item(2)?
            .call_method1("startswith", ("//",))?
            .is_truthy()?)
}

#[pyfunction(signature=(value,*,trim=false))]
fn starts_with_web_url(value: &Bound<'_, PyAny>, trim: bool) -> PyResult<bool> {
    scheme(value, trim, false)
}
#[pyfunction(signature=(value,*,trim=false))]
fn starts_with_forbidden_artifact_reference(
    value: &Bound<'_, PyAny>,
    trim: bool,
) -> PyResult<bool> {
    scheme(value, trim, true)
}
pub fn urls(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(starts_with_web_url, m)?)?;
    m.add_function(wrap_pyfunction!(
        starts_with_forbidden_artifact_reference,
        m
    )?)?;
    m.add(
        "__all__",
        vec![
            "starts_with_forbidden_artifact_reference",
            "starts_with_web_url",
        ],
    )?;
    Ok(())
}

#[pyfunction(signature=(payload,*,refs=None,score=None))]
fn attach_identity_qa<'py>(
    payload: &Bound<'py, PyAny>,
    refs: Option<&Bound<'py, PyAny>>,
    score: Option<&Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    let py = payload.py();
    let builtins = py.import("builtins")?;
    let result = if payload.is_truthy()? {
        builtins.call_method1("dict", (payload,))?
    } else {
        PyDict::new(py).into_any()
    };
    if let Some(refs) = refs {
        let keys = PyList::empty(py);
        for v in refs.try_iter()? {
            keys.append(v?.str()?)?;
        }
        result.set_item("ref_storage_keys", keys)?;
    }
    if let Some(score) = score {
        result.set_item(
            "identity_qa_score",
            builtins.call_method1("float", (score,))?,
        )?;
    }
    Ok(result)
}
#[pyfunction(signature=(panel,*,score=None))]
fn panel_with_identity_qa<'py>(
    panel: &Bound<'py, PyAny>,
    score: Option<&Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    let keys = PyList::empty(panel.py());
    if panel.call_method1("get", ("storage_key",))?.is_truthy()? {
        keys.append(panel.call_method1("get", ("storage_key",))?)?;
    }
    attach_identity_qa(panel, Some(keys.as_any()), score)
}
pub fn identity_qa(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let pd = py.import("pydantic")?;
    let ty = py.import("typing")?;
    let b = py.import("builtins")?;
    for n in ["Any", "Optional"] {
        m.add(n, ty.getattr(n)?)?;
    }
    for n in ["BaseModel", "Field"] {
        m.add(n, pd.getattr(n)?)?;
    }
    let kw = PyDict::new(py);
    let cfg = PyDict::new(py);
    cfg.set_item("extra", "allow")?;
    kw.set_item("__config__", cfg)?;
    kw.set_item("__module__", m.name()?)?;
    let refs = PyDict::new(py);
    refs.set_item("default_factory", b.getattr("list")?)?;
    kw.set_item(
        "ref_storage_keys",
        (
            b.getattr("list")?.get_item(b.getattr("str")?)?,
            pd.call_method("Field", (), Some(&refs))?,
        ),
    )?;
    kw.set_item(
        "identity_qa_score",
        (
            ty.getattr("Optional")?.get_item(b.getattr("float")?)?,
            py.None(),
        ),
    )?;
    m.add(
        "IdentityQaFields",
        pd.call_method(
            "create_model",
            PyTuple::new(py, ["IdentityQaFields"])?,
            Some(&kw),
        )?,
    )?;
    m.add_function(wrap_pyfunction!(attach_identity_qa, m)?)?;
    m.add_function(wrap_pyfunction!(panel_with_identity_qa, m)?)?;
    Ok(())
}
