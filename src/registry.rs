use crate::classes::frozen_classes;
use pyo3::{
    prelude::*,
    types::{PyDict, PyList, PyString, PyTuple},
};

const MODULE: &str = "hiob_contracts.planet_io";
#[pyfunction]
fn io_for<'p>(planet: &Bound<'p, PyAny>) -> PyResult<Bound<'p, PyAny>> {
    planet
        .py()
        .import(MODULE)?
        .getattr("_BY_PLANET")?
        .get_item(planet.call_method0("lower")?)
}
fn select<'p>(
    py: Python<'p>,
    accept: impl Fn(&Bound<'p, PyAny>) -> PyResult<bool>,
) -> PyResult<Bound<'p, PyTuple>> {
    let mut names = Vec::new();
    for row in py.import(MODULE)?.getattr("PLANET_IO")?.try_iter()? {
        let row = row?;
        if accept(&row)? {
            names.push(row.getattr("planet")?);
        }
    }
    PyTuple::new(py, names)
}
#[pyfunction]
fn needs_new_contract(py: Python<'_>) -> PyResult<Bound<'_, PyTuple>> {
    select(py, |row| {
        Ok(!(row.getattr("input_exists")?.is_truthy()?
            && row.getattr("output_exists")?.is_truthy()?))
    })
}
#[pyfunction]
fn dsl_ready(py: Python<'_>) -> PyResult<Bound<'_, PyTuple>> {
    let ready = py
        .import(MODULE)?
        .getattr("Conformance")?
        .getattr("TYPED_FULL")?;
    select(py, |row| Ok(row.getattr("conformance")?.is(&ready)))
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    m.add("__doc__","행성별 타입 계약과 SDK 진입점을 기록한다. conformance는 각 행성의 외부 워커를 포함한 정형화 수준이다.")?;
    let kw = PyDict::new(py);
    kw.set_item("module", m.name()?)?;
    kw.set_item("type", py.get_type::<PyString>())?;
    let enum_type = py.import("enum")?.getattr("Enum")?;
    let names = PyDict::new(py);
    for (n, v) in [
        ("TYPED_FULL", "typed_full"),
        ("TYPED_PARTIAL", "typed_partial"),
        ("DB_COUPLED", "db_coupled"),
    ] {
        names.set_item(n, v)?;
    }
    let cls = enum_type.call(("Conformance", names), Some(&kw))?;
    m.add("Enum", enum_type)?;
    m.add("Conformance", &cls)?;
    m.add("dataclass", py.import("dataclasses")?.getattr("dataclass")?)?;
    frozen_classes(m, include_str!("schema/planet_io.json"))?;
    let row_type = m.getattr("PlanetIO")?;
    let json = py
        .import("json")?
        .call_method1("loads", (include_str!("schema/planet_registry.json"),))?;
    let mut entries = Vec::new();
    let by_planet = PyDict::new(py);
    for row in json.try_iter()? {
        let fields = row?.cast_into::<PyList>()?;
        fields.set_item(6, cls.call1((fields.get_item(6)?,))?)?;
        let entry = row_type.call1(PyTuple::new(py, fields.iter())?)?;
        by_planet.set_item(entry.getattr("planet")?, &entry)?;
        entries.push(entry);
    }
    m.add("PLANET_IO", PyTuple::new(py, entries)?)?;
    m.add("_BY_PLANET", by_planet)?;
    m.add_function(wrap_pyfunction!(io_for, m)?)?;
    m.add_function(wrap_pyfunction!(dsl_ready, m)?)?;
    m.add_function(wrap_pyfunction!(needs_new_contract, m)?)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_lookup_and_classifications_use_the_same_records() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(MODULE)?;
            let rows = m.getattr("PLANET_IO")?;
            assert_eq!(rows.len()?, 9);
            for p in rows.try_iter()? {
                let p = p?;
                let name = p.getattr("planet")?.call_method0("upper")?;
                assert!(io_for(&name)?.is(&p));
                assert!(p.setattr("role", "other").is_err());
            }
            assert_eq!(dsl_ready(py)?.len(), 0);
            assert_eq!(needs_new_contract(py)?.len(), 0);
            let unknown = PyString::new(py, "unregistered");
            assert!(io_for(&unknown)
                .unwrap_err()
                .is_instance_of::<pyo3::exceptions::PyKeyError>(py));
            Ok(())
        })
        .unwrap();
    }
}
