#[allow(unused_imports)]
use pyo3::prelude::*;

pub mod boundaries;
pub mod brand;
pub mod classes;
pub mod digest;
pub mod execution;
pub mod identity;
pub mod overnight;
pub mod providers;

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

#[cfg(feature = "execution_backend")]
#[pymodule(name = "execution_backend")]
fn populate_execution_backend(m: &Bound<'_, PyModule>) -> PyResult<()> {
    execution::register(m)
}

#[cfg(feature = "defect_signal_provider")]
#[pymodule(name = "defect_signal_provider")]
fn populate_defect_signal_provider(m: &Bound<'_, PyModule>) -> PyResult<()> {
    providers::defects(m)
}

#[cfg(feature = "reel_kpi_provider")]
#[pymodule(name = "reel_kpi_provider")]
fn populate_reel_kpi_provider(m: &Bound<'_, PyModule>) -> PyResult<()> {
    providers::kpis(m)
}

#[cfg(feature = "url_policy")]
#[pymodule(name = "url_policy")]
fn populate_url_policy(m: &Bound<'_, PyModule>) -> PyResult<()> {
    boundaries::urls(m)
}

#[cfg(feature = "identity_qa_fields")]
#[pymodule(name = "identity_qa_fields")]
fn populate_identity_qa_fields(m: &Bound<'_, PyModule>) -> PyResult<()> {
    boundaries::identity_qa(m)
}
