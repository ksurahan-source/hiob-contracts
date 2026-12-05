#[cfg(any(
    feature = "digest",
    feature = "brand",
    feature = "identity",
    feature = "overnight"
))]
use pyo3::prelude::*;

pub mod brand;
pub mod digest;
pub mod identity;
pub mod overnight;

#[cfg(feature = "digest")]
#[pymodule(name = "digest")]
fn populate_digest(module: &Bound<'_, PyModule>) -> PyResult<()> {
    digest::register(module)
}

#[cfg(feature = "identity")]
#[pymodule(name = "character_identity_v1")]
fn populate_identity(module: &Bound<'_, PyModule>) -> PyResult<()> {
    identity::register(module)
}

#[cfg(feature = "brand")]
#[pymodule(name = "brand_scope")]
fn populate_brand(module: &Bound<'_, PyModule>) -> PyResult<()> {
    brand::register(module)
}

#[cfg(feature = "overnight")]
#[pymodule(name = "overnight_first_customer_v1")]
fn populate_overnight(module: &Bound<'_, PyModule>) -> PyResult<()> {
    overnight::register(module)
}
