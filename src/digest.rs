use pyo3::create_exception;
use pyo3::exceptions::{PyRecursionError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyFloat, PyList, PyString, PyTuple};
use sha2::{Digest, Sha256};
use std::collections::HashSet;

create_exception!(digest, DigestError, PyValueError);

#[pyfunction]
fn _reject_non_finite(obj: &Bound<'_, PyAny>) -> PyResult<()> {
    let mut active = HashSet::new();
    let mut work = vec![(obj.clone(), false)];
    while let Some((value, leaving)) = work.pop() {
        let id = value.as_ptr() as usize;
        if leaving {
            active.remove(&id);
            continue;
        }
        if let Ok(number) = value.cast::<PyFloat>() {
            if !number.value().is_finite() {
                return Err(DigestError::new_err(format!(
                    "non-finite float cannot be canonically serialized: {}",
                    value.repr()?
                )));
            }
            continue;
        }
        let children = if value.is_instance_of::<PyDict>() {
            value.call_method0("values")?
        } else if value.is_instance_of::<PyList>() || value.is_instance_of::<PyTuple>() {
            value.clone()
        } else {
            continue;
        };
        if !active.insert(id) {
            return Err(PyRecursionError::new_err(
                "maximum recursion depth exceeded",
            ));
        }
        work.push((value, true));
        let start = work.len();
        for child in children.try_iter()? {
            work.push((child?, false));
        }
        work[start..].reverse();
    }
    Ok(())
}

pub fn compact_json<'py>(
    obj: &Bound<'py, PyAny>,
    allow_nan: bool,
) -> PyResult<Bound<'py, PyString>> {
    let py = obj.py();
    let kw = PyDict::new(py);
    kw.set_item("sort_keys", true)?;
    kw.set_item("separators", (",", ":"))?;
    kw.set_item("ensure_ascii", false)?;
    kw.set_item("allow_nan", allow_nan)?;
    py.import("json")?
        .call_method("dumps", (obj,), Some(&kw))?
        .cast_into()
        .map_err(Into::into)
}

#[pyfunction]
fn canonical_json<'py>(obj: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyString>> {
    match compact_json(obj, false) {
        Ok(text) => Ok(text),
        Err(error) => {
            // Retain the specific non-finite and circular-reference errors on invalid input.
            _reject_non_finite(obj)?;
            Err(error)
        }
    }
}

#[pyfunction]
pub fn sha256_digest(obj: &Bound<'_, PyAny>) -> PyResult<String> {
    let text = canonical_json(obj)?
        .call_method1("encode", ("utf-8",))?
        .cast_into::<PyBytes>()?;
    Ok(format!("sha256:{:x}", Sha256::digest(text.as_bytes())))
}

#[pyfunction]
pub fn is_digest(value: &Bound<'_, PyAny>) -> PyResult<bool> {
    if !value.is_truthy()? {
        return Ok(false);
    }
    let module = value.py().import("hiob_contracts.factory.digest")?;
    module
        .getattr("DIGEST_RE")?
        .call_method1("fullmatch", (value,))?
        .is_truthy()
}

#[pyfunction(signature=(value,field="digest"))]
fn assert_digest<'py>(value: &Bound<'py, PyAny>, field: &str) -> PyResult<Bound<'py, PyAny>> {
    if !is_digest(value)? {
        return Err(DigestError::new_err(format!(
            "{field} is not a valid sha256 digest: {}",
            value.repr()?
        )));
    }
    Ok(value.clone())
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let error = py.get_type::<DigestError>();
    error.setattr("__module__", "hiob_contracts.factory.digest")?;
    m.add("DigestError", error)?;
    m.add("Digest", py.get_type::<PyString>())?;
    m.add(
        "DIGEST_RE",
        py.import("re")?
            .call_method1("compile", (r"^sha256:[0-9a-f]{64}\Z",))?,
    )?;
    m.add_function(wrap_pyfunction!(_reject_non_finite, m)?)?;
    m.add_function(wrap_pyfunction!(canonical_json, m)?)?;
    m.add_function(wrap_pyfunction!(sha256_digest, m)?)?;
    m.add_function(wrap_pyfunction!(is_digest, m)?)?;
    m.add_function(wrap_pyfunction!(assert_digest, m)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_digest_matches_the_typescript_and_private_worker_boundary() -> PyResult<()> {
        Python::initialize();
        Python::attach(|py| {
            let module = py.import("hiob_contracts.factory.digest")?;
            let digest = format!("sha256:{}", "a".repeat(64));
            assert!(module.call_method1("is_digest", (&digest,))?.is_truthy()?);
            for suffix in ["\n", "\r\n", " ", "\0"] {
                let malformed = format!("{digest}{suffix}");
                assert!(!module
                    .call_method1("is_digest", (&malformed,))?
                    .is_truthy()?);
                assert!(!module
                    .getattr("DIGEST_RE")?
                    .call_method1("match", (&malformed,))?
                    .is_truthy()?);
                assert!(module.call_method1("assert_digest", (malformed,)).is_err());
            }
            Ok(())
        })
    }
}
