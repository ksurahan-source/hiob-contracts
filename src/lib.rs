use pyo3::prelude::*;
use pyo3::types::PyDict;

mod brand;
mod digest;
mod identity;
mod overnight;

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let modules = py
        .import("sys")?
        .getattr("modules")?
        .cast_into::<PyDict>()?;
    for (name, register) in [
        (
            "hiob_contracts.factory.digest",
            digest::register as fn(&Bound<'_, PyModule>) -> PyResult<()>,
        ),
        ("hiob_contracts.brand_scope", brand::register),
        ("hiob_contracts.character_identity_v1", identity::register),
        (
            "hiob_contracts.overnight_first_customer_v1",
            overnight::register,
        ),
    ] {
        let module = PyModule::new(py, name)?;
        register(&module)?;
        modules.set_item(name, &module)?;
        m.add(name.rsplit('.').next().unwrap(), module)?;
    }
    Ok(())
}
