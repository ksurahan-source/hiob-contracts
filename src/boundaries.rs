use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyTuple};

fn scheme(
    value: &Bound<'_, PyAny>,
    trim: Option<&Bound<'_, PyAny>>,
    embedded: bool,
) -> PyResult<bool> {
    let text = if trim.map(|v| v.is_truthy()).transpose()?.unwrap_or(false) {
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

#[pyfunction(signature=(value,*,trim=None),text_signature="(value, *, trim=False)")]
fn starts_with_web_url(
    value: &Bound<'_, PyAny>,
    trim: Option<&Bound<'_, PyAny>>,
) -> PyResult<bool> {
    scheme(value, trim, false)
}
#[pyfunction(signature=(value,*,trim=None),text_signature="(value, *, trim=False)")]
fn starts_with_forbidden_artifact_reference(
    value: &Bound<'_, PyAny>,
    trim: Option<&Bound<'_, PyAny>>,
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn qa_fields_and_urls_keep_contract_boundaries() {
        Python::attach(|py| -> PyResult<()> {
            let qa = py.import("hiob_contracts.identity_qa_fields")?;
            let out = PyDict::new(py);
            out.set_item("id", "p1")?;
            let opts = PyDict::new(py);
            opts.set_item("refs", ["r2/key/a", "r2/key/b"])?;
            opts.set_item("score", 0.71)?;
            let result = qa.call_method("attach_identity_qa", (&out,), Some(&opts))?;
            let model = qa
                .getattr("IdentityQaFields")?
                .call_method1("model_validate", (result,))?;
            assert!(model
                .getattr("ref_storage_keys")?
                .eq(["r2/key/a", "r2/key/b"])?);
            assert!(model.getattr("identity_qa_score")?.eq(0.71)?);
            assert!(model.getattr("id")?.eq("p1")?);
            assert_eq!(out.len(), 1);
            let urls = py.import("hiob_contracts.url_policy")?;
            for (url, web, forbidden) in [
                ("HTTP://example.org", true, true),
                ("data:text/plain,a", false, true),
                ("file:asset", false, true),
                ("https:opaque", false, false),
                ("asset-key", false, false),
            ] {
                assert_eq!(
                    urls.call_method1("starts_with_web_url", (url,))?
                        .is_truthy()?,
                    web
                );
                assert_eq!(
                    urls.call_method1("starts_with_forbidden_artifact_reference", (url,))?
                        .is_truthy()?,
                    forbidden
                );
            }
            Ok(())
        })
        .unwrap();
    }
}
