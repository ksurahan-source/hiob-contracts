use pyo3::{
    exceptions::PyTypeError,
    prelude::*,
    types::{PyDict, PyModule},
};
type Obj<'p> = Bound<'p, PyAny>;
const MOD: &str = "hiob_contracts.storyboard_two_stage_v1";
#[derive(Clone, Copy)]
pub(super) struct Capability {
    class: &'static str,
    registry: &'static str,
    body: &'static str,
    label: &'static str,
    requires: &'static str,
    unminted: &'static str,
    invalid: &'static str,
}
pub(super) const AUTH: Capability = Capability {
    class: "VerifiedFactoryPaidBudgetAuthorityV2",
    registry: "_VERIFIED_AUTHORITY_REGISTRY_V2",
    body: "FactoryPaidBudgetResolutionV2",
    label: "verified paid authority",
    requires: "execution requires VerifiedFactoryPaidBudgetAuthorityV2",
    unminted: "unminted verified paid authority capability",
    invalid: "paid authority capability is not profile-resolved",
};
pub(super) const IMAGE: Capability = Capability {
    class: "VerifiedStoryboardImageProviderRequestV1",
    registry: "_VERIFIED_IMAGE_REQUEST_REGISTRY_V1",
    body: "StoryboardImageProviderRequestV1",
    label: "verified image request",
    requires: "provider call requires VerifiedStoryboardImageProviderRequestV1",
    unminted: "unminted verified image request capability",
    invalid: "verified image request capability is invalid",
};
pub(super) const SCENE: Capability = Capability {
    class: "VerifiedStoryboardSceneVideoRequestV1",
    registry: "_VERIFIED_SCENE_VIDEO_REQUEST_REGISTRY_V1",
    body: "StoryboardSceneVideoRequestV1",
    label: "verified scene request",
    requires: "provider call requires VerifiedStoryboardSceneVideoRequestV1",
    unminted: "unminted verified scene request capability",
    invalid: "verified scene request capability is invalid",
};
pub(super) const HISTORICAL: Capability = Capability {
    class: "VerifiedFactoryPaidOperationHistoricalEvidenceV2",
    registry: "_VERIFIED_HISTORICAL_EVIDENCE_REGISTRY_V2",
    body: "FactoryPaidOperationHistoricalEvidenceV2",
    label: "verified historical evidence",
    requires: "terminal reconciliation requires VerifiedFactoryPaidOperationHistoricalEvidenceV2",
    unminted: "unminted historical evidence capability",
    invalid: "historical evidence capability is invalid",
};
#[pyclass(frozen)]
struct Registry {
    kind: &'static str,
    snapshots: Py<PyAny>,
}
#[pymethods]
impl Registry {
    // Historical debug callers may invalidate a handle. Only verified Rust paths can mint one.
    fn __setitem__(&self, key: &Obj<'_>, _value: &Obj<'_>) -> PyResult<()> {
        self.snapshots.bind(key.py()).set_item(key, key.py().None())
    }
}
fn snapshots(m: &Bound<'_, PyModule>, spec: Capability) -> PyResult<Py<PyAny>> {
    let registry = m.getattr(spec.registry)?.extract::<PyRef<'_, Registry>>()?;
    if registry.kind != spec.class {
        return Err(PyTypeError::new_err(spec.invalid));
    }
    Ok(registry.snapshots.clone_ref(m.py()))
}
pub(super) fn mint<'p>(spec: Capability, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    let m = py.import(MOD)?;
    let token = py
        .import("builtins")?
        .getattr("object")?
        .call_method1("__new__", (m.getattr(spec.class)?,))?;
    snapshots(&m, spec)?
        .bind(py)
        .set_item(&token, value.call_method0("model_dump_json")?)?;
    Ok(token)
}
fn read<'p>(spec: Capability, capability: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = capability.py();
    let m = py.import(MOD)?;
    if !capability.get_type().is(&m.getattr(spec.class)?) {
        return Err(PyTypeError::new_err(spec.requires));
    }
    let snapshots = snapshots(&m, spec)?;
    let value = snapshots.bind(py).get_item(capability).map_err(|e| {
        if e.is_instance_of::<pyo3::exceptions::PyKeyError>(py) {
            PyTypeError::new_err(spec.unminted)
        } else {
            e
        }
    })?;
    if value.is_none() {
        return Err(PyTypeError::new_err(spec.invalid));
    }
    m.getattr(spec.body)?
        .call_method1("model_validate_json", (value,))
}
#[pyfunction]
fn _unwrap_verified_factory_paid_budget_resolution_v2<'p>(
    capability: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    read(AUTH, capability)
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
fn spec(obj: &Obj<'_>) -> PyResult<Capability> {
    let name = obj.get_type().name()?;
    [AUTH, IMAGE, SCENE, HISTORICAL]
        .into_iter()
        .find(|s| name.to_str().is_ok_and(|n| n == s.class))
        .ok_or_else(|| PyTypeError::new_err("unknown storyboard capability type"))
}
#[pyfunction(signature=(obj,request,*,_token))]
fn reject_request_init(obj: &Obj<'_>, request: &Obj<'_>, _token: &Obj<'_>) -> PyResult<()> {
    let _ = request;
    Err(PyTypeError::new_err(format!(
        "{} can only be minted by from_verified",
        spec(obj)?.label
    )))
}
#[pyfunction(signature=(_obj,evidence,*,_token))]
fn reject_historical_init(_obj: &Obj<'_>, evidence: &Obj<'_>, _token: &Obj<'_>) -> PyResult<()> {
    let _ = evidence;
    Err(PyTypeError::new_err(
        "verified historical evidence can only be minted by from_verified",
    ))
}
#[pyfunction]
fn sealed_repr(obj: &Obj<'_>) -> PyResult<String> {
    Ok(format!("{}(<sealed>)", spec(obj)?.class))
}
#[pyfunction]
fn reject_set(obj: &Obj<'_>, _name: &Obj<'_>, _value: &Obj<'_>) -> PyResult<()> {
    Err(PyTypeError::new_err(format!(
        "{} is immutable",
        spec(obj)?.label
    )))
}
#[pyfunction]
fn reject_del(obj: &Obj<'_>, _name: &Obj<'_>) -> PyResult<()> {
    Err(PyTypeError::new_err(format!(
        "{} is immutable",
        spec(obj)?.label
    )))
}
#[pyfunction]
fn reject_copy(obj: &Obj<'_>) -> PyResult<()> {
    Err(PyTypeError::new_err(format!(
        "{} cannot be copied",
        spec(obj)?.label
    )))
}
#[pyfunction]
fn reject_deepcopy(obj: &Obj<'_>, _memo: &Obj<'_>) -> PyResult<()> {
    Err(PyTypeError::new_err(format!(
        "{} cannot be copied",
        spec(obj)?.label
    )))
}
#[pyfunction]
fn reject_reduce(obj: &Obj<'_>, _protocol: &Obj<'_>) -> PyResult<()> {
    Err(PyTypeError::new_err(format!(
        "{} is not serializable",
        spec(obj)?.label
    )))
}
pub(super) fn install_capability(m: &Bound<'_, PyModule>, kind: &str) -> PyResult<()> {
    let spec = [AUTH, IMAGE, SCENE, HISTORICAL]
        .into_iter()
        .find(|s| s.class == kind)
        .ok_or_else(|| PyTypeError::new_err("unknown capability class"))?;
    let py = m.py();
    let builtins = py.import("builtins")?;
    let ns = PyDict::new(py);
    ns.set_item("__slots__", ("__weakref__",))?;
    let class = crate::classes::namespaces(m, spec.class, &builtins.getattr("object")?, &ns)?;
    m.add(
        spec.registry,
        Py::new(
            py,
            Registry {
                kind: spec.class,
                snapshots: py
                    .import("weakref")?
                    .call_method0("WeakKeyDictionary")?
                    .unbind(),
            },
        )?,
    )?;
    for (key, f, property) in [
        (
            "__init__",
            if spec.class == AUTH.class {
                wrap_pyfunction!(reject_init, m)?
            } else if spec.class == HISTORICAL.class {
                wrap_pyfunction!(reject_historical_init, m)?
            } else {
                wrap_pyfunction!(reject_request_init, m)?
            },
            false,
        ),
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
        if property && spec.class != AUTH.class
            || spec.class == IMAGE.class
                && matches!(key, "__delattr__" | "__copy__" | "__deepcopy__")
        {
            continue;
        }
        let method = crate::classes::instance_method(m, spec.class, key, f.into_any())?;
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
    m.add_function(wrap_pyfunction!(
        require_verified_factory_paid_operation_historical_evidence_v2,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        require_verified_storyboard_scene_video_request_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        require_verified_storyboard_image_provider_request_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        _unwrap_verified_factory_paid_budget_authority_v2,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        _unwrap_verified_factory_paid_budget_resolution_v2,
        m
    )?)
}

#[pyfunction]
fn require_verified_storyboard_image_provider_request_v1<'p>(
    capability: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    read(IMAGE, capability)
}

#[pyfunction]
fn require_verified_storyboard_scene_video_request_v1<'p>(
    capability: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    read(SCENE, capability)
}

#[pyfunction]
fn require_verified_factory_paid_operation_historical_evidence_v2<'p>(
    capability: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    read(HISTORICAL, capability)
}
