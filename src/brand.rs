use pyo3::exceptions::{PyAttributeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyFrozenSet, PyString};

const MOD: &str = "hiob_contracts.brand_scope";
const INVALID: &str = "text must contain valid Unicode scalar values";
const SPACE:&str="\u{0009}\u{000a}\u{000b}\u{000c}\u{000d} \u{00a0}\u{1680}\u{2000}\u{2001}\u{2002}\u{2003}\u{2004}\u{2005}\u{2006}\u{2007}\u{2008}\u{2009}\u{200a}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}\u{feff}";

#[pyfunction]
fn has_surrounding_contract_whitespace(value: &Bound<'_, PyAny>) -> PyResult<bool> {
    if !value.is_truthy()? {
        return Ok(false);
    }
    let space = value.py().import(MOD)?.getattr("_CONTRACT_WHITESPACE")?;
    Ok(space.contains(value.get_item(0)?)? || space.contains(value.get_item(-1)?)?)
}
#[pyfunction]
fn is_contract_blank(value: &Bound<'_, PyAny>) -> PyResult<bool> {
    if !value.is_truthy()? {
        return Ok(true);
    }
    let space = value.py().import(MOD)?.getattr("_CONTRACT_WHITESPACE")?;
    for c in value.try_iter()? {
        if !space.contains(c?)? {
            return Ok(false);
        }
    }
    Ok(true)
}
#[pyfunction]
fn normalize_unicode_scalars(value: &Bound<'_, PyString>) -> PyResult<String> {
    if let Ok(s) = value.extract::<String>() {
        return Ok(s);
    }
    // CPython strings can represent both halves of a valid UTF-16 pair separately.
    let bytes = value
        .call_method1("encode", ("utf-16-le", "surrogatepass"))?
        .cast_into::<PyBytes>()?;
    let units = bytes
        .as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .copied()
        .map(u16::from_le_bytes);
    char::decode_utf16(units)
        .collect::<Result<String, _>>()
        .map_err(|_| PyValueError::new_err(INVALID))
}
#[pyfunction]
fn canonical_brand_slug(value: &Bound<'_, PyAny>) -> PyResult<String> {
    let text = value
        .cast::<PyString>()
        .map_err(|_| PyValueError::new_err("brand_slug must be text"))?;
    let text = normalize_unicode_scalars(text)?;
    if text.starts_with(|c: char| SPACE.contains(c)) || text.ends_with(|c: char| SPACE.contains(c))
    {
        return Err(PyValueError::new_err(
            "brand_slug must not have surrounding whitespace",
        ));
    }
    if text.chars().any(char::is_control) {
        return Err(PyValueError::new_err(
            "brand_slug must not contain control characters",
        ));
    }
    Ok(text)
}

// Ares defines the shared NonBlankStr after importing the factory kernel.
#[pyfunction]
fn __getattr__<'py>(py: Python<'py>, name: &str) -> PyResult<Bound<'py, PyAny>> {
    if name != "CanonicalBrandSlug" && name != "NonBlankStr" {
        return Err(PyAttributeError::new_err(format!(
            "module '{MOD}' has no attribute '{name}'"
        )));
    }
    let m = py.import(MOD)?;
    let nonblank = py
        .import("hiob_contracts.ares_script_revision_v1")?
        .getattr("NonBlankStr")?;
    let rule = py
        .import("pydantic")?
        .call_method1("AfterValidator", (m.getattr("canonical_brand_slug")?,))?;
    let brand = py
        .import("typing")?
        .getattr("Annotated")?
        .get_item((&nonblank, rule))?;
    m.setattr("NonBlankStr", nonblank)?;
    m.setattr("CanonicalBrandSlug", brand)?;
    m.getattr(name)
}
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let chars: Vec<_> = SPACE.chars().map(|c| c.to_string()).collect();
    m.add("_CONTRACT_WHITESPACE", PyFrozenSet::new(m.py(), &chars)?)?;
    m.add("_INVALID_UNICODE_SCALARS", INVALID)?;

    m.add_function(wrap_pyfunction!(has_surrounding_contract_whitespace, m)?)?;
    m.add_function(wrap_pyfunction!(is_contract_blank, m)?)?;
    m.add_function(wrap_pyfunction!(normalize_unicode_scalars, m)?)?;
    m.add_function(wrap_pyfunction!(canonical_brand_slug, m)?)?;
    m.add_function(wrap_pyfunction!(__getattr__, m)?)?;
    m.setattr(
        "__all__",
        vec![
            "CanonicalBrandSlug",
            "canonical_brand_slug",
            "has_surrounding_contract_whitespace",
            "is_contract_blank",
            "normalize_unicode_scalars",
        ],
    )?;
    Ok(())
}
