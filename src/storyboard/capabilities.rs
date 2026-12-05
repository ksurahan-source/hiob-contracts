use pyo3::{
    exceptions::PyTypeError,
    prelude::*,
    types::{PyDict, PyModule},
};
type Obj<'p> = Bound<'p, PyAny>;
const MOD: &str = "hiob_contracts.storyboard_two_stage_v1";
pub(super) const AUTH: &str = "VerifiedFactoryPaidBudgetAuthorityV2";
const REGISTRY: &str = "_VERIFIED_AUTHORITY_REGISTRY_V2";
const BODY: &str = "FactoryPaidBudgetResolutionV2";

#[pyclass(frozen)]
struct Registry {
    snapshots: Py<PyAny>,
}
#[pymethods]
impl Registry {
    // Historical debug callers may invalidate a handle. Only verified Rust paths can mint one.
    fn __setitem__(&self, key: &Obj<'_>, _value: &Obj<'_>) -> PyResult<()> {
        self.snapshots.bind(key.py()).set_item(key, key.py().None())
    }
}
fn snapshots(m: &Bound<'_, PyModule>, name: &str) -> PyResult<Py<PyAny>> {
    Ok(m.getattr(name)?
        .extract::<PyRef<'_, Registry>>()?
        .snapshots
        .clone_ref(m.py()))
}
pub(super) fn mint_authority<'p>(resolution: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = resolution.py();
    let m = py.import(MOD)?;
    let token = py
        .import("builtins")?
        .getattr("object")?
        .call_method1("__new__", (m.getattr(AUTH)?,))?;
    snapshots(&m, REGISTRY)?
        .bind(py)
        .set_item(&token, resolution.call_method0("model_dump_json")?)?;
    Ok(token)
}
#[pyfunction]
fn _unwrap_verified_factory_paid_budget_resolution_v2<'p>(
    capability: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let py = capability.py();
    let m = py.import(MOD)?;
    if !capability.get_type().is(&m.getattr(AUTH)?) {
        return Err(PyTypeError::new_err(
            "execution requires VerifiedFactoryPaidBudgetAuthorityV2",
        ));
    }
    let registry = snapshots(&m, REGISTRY)?;
    let snapshot = registry.bind(py).get_item(capability).map_err(|err| {
        if err.is_instance_of::<pyo3::exceptions::PyKeyError>(py) {
            PyTypeError::new_err("unminted verified paid authority capability")
        } else {
            err
        }
    })?;
    if snapshot.is_none() {
        return Err(PyTypeError::new_err(
            "paid authority capability is not profile-resolved",
        ));
    }
    m.getattr(BODY)?
        .call_method1("model_validate_json", (snapshot,))
}
#[pyfunction]
fn _unwrap_verified_factory_paid_budget_authority_v2<'p>(
    capability: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    _unwrap_verified_factory_paid_budget_resolution_v2(capability)?.getattr("paid_budget_authority")
}
#[pyfunction(signature=(_obj,resolution,*,_token))]
fn reject_init(_obj: &Obj<'_>, resolution: &Obj<'_>, _token: &Obj<'_>) -> PyResult<()> {
    let _ = resolution;
    Err(PyTypeError::new_err(
        "verified authority can only be minted by resolution.from_verified",
    ))
}
#[pyfunction]
fn cost_profile<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    _unwrap_verified_factory_paid_budget_resolution_v2(obj)?.getattr("cost_profile")
}
#[pyfunction]
fn approval_receipt<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    _unwrap_verified_factory_paid_budget_resolution_v2(obj)?.getattr("approval_receipt")
}
#[pyfunction]
fn sealed_repr(_obj: &Obj<'_>) -> String {
    format!("{AUTH}(<sealed>)")
}
#[pyfunction]
fn reject_set(_obj: &Obj<'_>, _name: &Obj<'_>, _value: &Obj<'_>) -> PyResult<()> {
    Err(PyTypeError::new_err("verified paid authority is immutable"))
}
#[pyfunction]
fn reject_del(_obj: &Obj<'_>, _name: &Obj<'_>) -> PyResult<()> {
    Err(PyTypeError::new_err("verified paid authority is immutable"))
}
#[pyfunction]
fn reject_copy(_obj: &Obj<'_>) -> PyResult<()> {
    Err(PyTypeError::new_err(
        "verified paid authority cannot be copied",
    ))
}
#[pyfunction]
fn reject_deepcopy(_obj: &Obj<'_>, _memo: &Obj<'_>) -> PyResult<()> {
    Err(PyTypeError::new_err(
        "verified paid authority cannot be copied",
    ))
}
#[pyfunction]
fn reject_reduce(_obj: &Obj<'_>, _protocol: &Obj<'_>) -> PyResult<()> {
    Err(PyTypeError::new_err(
        "verified paid authority is not serializable",
    ))
}
#[pyfunction]
fn _install_authority_capability(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let builtins = py.import("builtins")?;
    let ns = PyDict::new(py);
    ns.set_item("__slots__", ("__weakref__",))?;
    let class = crate::classes::namespaces(m, AUTH, &builtins.getattr("object")?, &ns)?;
    m.add(
        REGISTRY,
        Py::new(
            py,
            Registry {
                snapshots: py
                    .import("weakref")?
                    .call_method0("WeakKeyDictionary")?
                    .unbind(),
            },
        )?,
    )?;
    for (key, f, property) in [
        ("__init__", wrap_pyfunction!(reject_init, m)?, false),
        (
            "authority",
            wrap_pyfunction!(_unwrap_verified_factory_paid_budget_authority_v2, m)?,
            true,
        ),
        ("cost_profile", wrap_pyfunction!(cost_profile, m)?, true),
        (
            "approval_receipt",
            wrap_pyfunction!(approval_receipt, m)?,
            true,
        ),
        ("__setattr__", wrap_pyfunction!(reject_set, m)?, false),
        ("__delattr__", wrap_pyfunction!(reject_del, m)?, false),
        ("__copy__", wrap_pyfunction!(reject_copy, m)?, false),
        ("__deepcopy__", wrap_pyfunction!(reject_deepcopy, m)?, false),
        ("__reduce_ex__", wrap_pyfunction!(reject_reduce, m)?, false),
        ("__repr__", wrap_pyfunction!(sealed_repr, m)?, false),
    ] {
        let method = crate::classes::instance_method(m, AUTH, key, f.into_any())?;
        class.setattr(
            key,
            if property {
                builtins.call_method1("property", (method,))?
            } else {
                method
            },
        )?;
    }
    Ok(())
}
pub(super) fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(_install_authority_capability, m)?)?;
    m.add_function(wrap_pyfunction!(
        _unwrap_verified_factory_paid_budget_authority_v2,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        _unwrap_verified_factory_paid_budget_resolution_v2,
        m
    )?)
}
