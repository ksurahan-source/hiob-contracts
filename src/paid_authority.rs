use crate::{
    classes::instance_method,
    typed_fields::{imports, model, schema},
};
use pyo3::{
    exceptions::{PyTypeError, PyValueError},
    prelude::*,
    types::{PyDict, PySet, PyTuple},
};
type Obj<'p> = Bound<'p, PyAny>;
const MOD: &str = "hiob_contracts.factory_paid_budget_authority_v1";
const AUTH: &str = "FactoryPaidBudgetAuthorityV1";
const RECEIPT: &str = "FactoryPaidBudgetApprovalReceiptV1";
const VERIFIED: &str = "VerifiedFactoryPaidBudgetAuthorityV1";
const PROTOCOL: &str = "FactoryPaidBudgetApprovalResolverV1";
const APPROVAL_VERSION: &str = "FactoryPaidBudgetApprovalReceipt.v1";
const AUTH_VERSION: &str = "FactoryPaidBudgetAuthority.v1";
fn check(ok: bool, msg: &str) -> PyResult<()> {
    if ok {
        Ok(())
    } else {
        Err(PyValueError::new_err(msg.to_owned()))
    }
}
#[pyfunction]
fn _as_json_dict<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    if value.is_instance(&py.import("pydantic")?.getattr("BaseModel")?)? {
        let kw = PyDict::new(py);
        kw.set_item("mode", "json")?;
        value.call_method("model_dump", (), Some(&kw))
    } else {
        py.get_type::<PyDict>().call1((value,))
    }
}
#[pyfunction]
fn factory_paid_call_cardinality_v1<'p>(all_beat_count: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    let d = PyDict::new(all_beat_count.py());
    d.set_item("script", 1)?;
    for k in ["image", "video", "voice"] {
        d.set_item(k, all_beat_count)?;
    }
    d.set_item("render", 1)?;
    for k in ["retries", "fallbacks", "character_lock"] {
        d.set_item(k, 0)?;
    }
    Ok(d)
}
fn projected<'p>(v: &Obj<'p>, key: &str, tag: &str, fields: &[&str]) -> PyResult<Obj<'p>> {
    let source = _as_json_dict(v)?;
    let d = PyDict::new(v.py());
    d.set_item(key, tag)?;
    for k in fields {
        d.set_item(*k, source.get_item(*k)?)?;
    }
    v.py()
        .import(MOD)?
        .call_method1("canonical_contract_digest_v1", (d,))
}
#[pyfunction]
fn derive_factory_paid_budget_approval_subject_digest_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    projected(
        value,
        "contract_version",
        "FactoryPaidBudgetApprovalSubject.v1",
        &[
            "workspace_id",
            "run_id",
            "factory_revision",
            "all_beat_count",
            "paid_calls",
            "max_total_cost_microunits",
            "currency",
            "cost_profile_digest",
            "pricing_policy_revision",
        ],
    )
}
#[pyfunction]
fn derive_factory_paid_budget_idempotency_key_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    projected(
        value,
        "purpose",
        "factory-paid-budget-authority.v1",
        &[
            "workspace_id",
            "run_id",
            "factory_revision",
            "approval_subject_digest",
            "approval_receipt_id",
            "approval_receipt_digest",
            "cost_profile_digest",
            "pricing_policy_revision",
        ],
    )
}
fn digest<'p>(value: &Obj<'p>, field: &str) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(value.py());
    kw.set_item("exclude", PySet::new(value.py(), [field])?)?;
    value
        .py()
        .import(MOD)?
        .call_method("canonical_contract_digest_v1", (value,), Some(&kw))
}
#[pyfunction]
fn derive_factory_paid_budget_authority_digest_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    digest(value, "authority_digest")
}
#[pyfunction]
fn derive_factory_paid_budget_approval_receipt_digest_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    digest(value, "receipt_digest")
}
fn bind_cost_scope(obj: &Obj<'_>) -> PyResult<()> {
    check(
        obj.getattr("paid_calls")?.call_method0("model_dump")?.eq(
            factory_paid_call_cardinality_v1(&obj.getattr("all_beat_count")?)?,
        )?,
        "paid_calls must equal exact all_beat_count cardinality",
    )?;
    check(
        obj.getattr("approval_subject_digest")?
            .eq(derive_factory_paid_budget_approval_subject_digest_v1(obj)?)?,
        "approval_subject_digest does not match paid budget scope",
    )
}
#[pyfunction]
fn bind_authority<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    bind_cost_scope(obj)?;
    check(
        obj.getattr("idempotency_key")?
            .eq(derive_factory_paid_budget_idempotency_key_v1(obj)?)?,
        "idempotency_key does not match approval and budget authority",
    )?;
    check(
        obj.getattr("authority_digest")?
            .eq(derive_factory_paid_budget_authority_digest_v1(obj)?)?,
        "authority_digest does not match factory paid budget authority",
    )?;
    Ok(obj.clone())
}
fn parse_time<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    value.py().import(MOD)?.call_method1("_parse_utc", (value,))
}
#[pyfunction]
fn bind_receipt<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(
        obj.getattr("transaction_audit_id")?
            .eq(obj.getattr("receipt_id")?)?,
        "transaction_audit_id must equal receipt_id",
    )?;
    bind_cost_scope(obj)?;
    let start = parse_time(&obj.getattr("approved_at_utc")?)?;
    let end = parse_time(&obj.getattr("expires_at_utc")?)?;
    check(
        end.gt(&start)?,
        "expires_at_utc must follow approved_at_utc",
    )?;
    let revoked = obj.getattr("revoked_at_utc")?;
    if !revoked.is_none() {
        let at = parse_time(&revoked)?;
        check(
            at.ge(&start)? && at.le(&end)?,
            "revoked_at_utc must fall within approval lifetime",
        )?;
    }
    check(
        obj.getattr("receipt_digest")?
            .eq(derive_factory_paid_budget_approval_receipt_digest_v1(obj)?)?,
        "receipt_digest does not match approval receipt",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn structurally_binds(obj: &Obj<'_>, authority: &Obj<'_>) -> PyResult<bool> {
    for (receipt, expected) in [
        ("receipt_id", "approval_receipt_id"),
        ("receipt_digest", "approval_receipt_digest"),
        ("workspace_id", "workspace_id"),
        ("run_id", "run_id"),
        ("factory_revision", "factory_revision"),
        ("all_beat_count", "all_beat_count"),
        ("paid_calls", "paid_calls"),
        ("max_total_cost_microunits", "max_total_cost_microunits"),
        ("currency", "currency"),
        ("cost_profile_digest", "cost_profile_digest"),
        ("pricing_policy_revision", "pricing_policy_revision"),
        ("approval_subject_digest", "approval_subject_digest"),
    ] {
        if !obj.getattr(receipt)?.eq(authority.getattr(expected)?)? {
            return Ok(false);
        }
    }
    Ok(true)
}
#[pyfunction(signature=(obj,authority,*,at_utc,resolver))]
fn authorizes(
    obj: &Obj<'_>,
    authority: &Obj<'_>,
    at_utc: &Obj<'_>,
    resolver: &Obj<'_>,
) -> PyResult<bool> {
    if !structurally_binds(obj, authority)? {
        return Ok(false);
    }
    let at = parse_time(at_utc)?;
    if at.lt(parse_time(&obj.getattr("approved_at_utc")?)?)?
        || at.ge(parse_time(&obj.getattr("expires_at_utc")?)?)?
        || !obj.getattr("revoked_at_utc")?.is_none()
    {
        return Ok(false);
    }
    let kw = PyDict::new(obj.py());
    for f in [
        "receipt_id",
        "receipt_digest",
        "workspace_id",
        "run_id",
        "factory_revision",
        "state_revision",
        "policy_version",
        "approval_subject_digest",
        "approver_account_id",
        "cost_profile_digest",
        "pricing_policy_revision",
    ] {
        kw.set_item(f, obj.getattr(f)?)?;
    }
    resolver
        .call_method("is_current_approval", (), Some(&kw))?
        .extract()
}
#[pyclass]
struct AuthorityRegistry {
    snapshots: Py<PyAny>,
}
fn registry(m: &Bound<'_, PyModule>) -> PyResult<Py<PyAny>> {
    Ok(m.getattr("_registry")?
        .extract::<PyRef<'_, AuthorityRegistry>>()?
        .snapshots
        .clone_ref(m.py()))
}
#[pyfunction(signature=(cls,value,*,approval_receipt,at_utc,resolver))]
fn from_verified<'p>(
    cls: &Obj<'p>,
    value: &Obj<'p>,
    approval_receipt: &Obj<'p>,
    at_utc: &Obj<'p>,
    resolver: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let m = py.import(MOD)?;
    let authority = m
        .getattr(AUTH)?
        .call_method1("model_validate", (_as_json_dict(value)?,))?;
    let receipt_class = m.getattr(RECEIPT)?;
    check(
        approval_receipt.is_instance(&receipt_class)?,
        "authority requires current durable approval",
    )?;
    let receipt =
        receipt_class.call_method1("model_validate", (_as_json_dict(approval_receipt)?,))?;
    check(
        authorizes(&receipt, &authority, at_utc, resolver)?,
        "authority requires current durable approval",
    )?;
    let token = py
        .import("builtins")?
        .getattr("object")?
        .call_method1("__new__", (m.getattr(VERIFIED)?,))?;
    // Store the approved bytes. SDK callers can mutate their own detached views.
    registry(&m)?
        .bind(py)
        .set_item(&token, authority.call_method0("model_dump_json")?)?;
    Ok(token)
}
#[pyfunction]
fn _unwrap_verified_factory_paid_budget_authority_v1<'p>(
    capability: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let py = capability.py();
    let m = py.import(MOD)?;
    if !capability.get_type().is(&m.getattr(VERIFIED)?) {
        return Err(PyTypeError::new_err(
            "execution requires VerifiedFactoryPaidBudgetAuthorityV1",
        ));
    }
    let snapshots = registry(&m)?;
    let snapshot = snapshots.bind(py).call_method1("get", (capability,))?;
    if snapshot.is_none() {
        return Err(PyTypeError::new_err(
            "unminted verified paid authority capability",
        ));
    }
    m.getattr(AUTH)?
        .call_method1("model_validate_json", (snapshot,))
}
#[pyfunction(signature=(_obj,authority,*,_token))]
fn verified_init(_obj: &Obj<'_>, authority: &Obj<'_>, _token: &Obj<'_>) -> PyResult<()> {
    let _ = authority;
    Err(PyTypeError::new_err(
        "verified authority can only be minted by from_verified",
    ))
}
#[pyfunction]
fn view<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    _unwrap_verified_factory_paid_budget_authority_v1(obj)
}
#[pyfunction]
fn reject_set(_obj: &Obj<'_>, _name: &Obj<'_>, _value: &Obj<'_>) -> PyResult<()> {
    Err(PyTypeError::new_err("verified paid authority is immutable"))
}
#[pyfunction]
fn reject_delete(_obj: &Obj<'_>, _name: &Obj<'_>) -> PyResult<()> {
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
fn reject_pickle(_obj: &Obj<'_>, _protocol: &Obj<'_>) -> PyResult<()> {
    Err(PyTypeError::new_err(
        "verified paid authority is not serializable",
    ))
}
#[pyfunction]
fn verified_repr(_obj: &Obj<'_>) -> &'static str {
    "VerifiedFactoryPaidBudgetAuthorityV1(<sealed>)"
}
#[allow(clippy::too_many_arguments)]
#[pyfunction(signature=(_obj,*,receipt_id,receipt_digest,workspace_id,run_id,factory_revision,state_revision,policy_version,approval_subject_digest,approver_account_id,cost_profile_digest,pricing_policy_revision))]
fn protocol_method(
    _obj: &Obj<'_>,
    receipt_id: &Obj<'_>,
    receipt_digest: &Obj<'_>,
    workspace_id: &Obj<'_>,
    run_id: &Obj<'_>,
    factory_revision: &Obj<'_>,
    state_revision: &Obj<'_>,
    policy_version: &Obj<'_>,
    approval_subject_digest: &Obj<'_>,
    approver_account_id: &Obj<'_>,
    cost_profile_digest: &Obj<'_>,
    pricing_policy_revision: &Obj<'_>,
) {
    let _ = (
        receipt_id,
        receipt_digest,
        workspace_id,
        run_id,
        factory_revision,
        state_revision,
        policy_version,
        approval_subject_digest,
        approver_account_id,
        cost_profile_digest,
        pricing_policy_revision,
    );
}
#[allow(clippy::too_many_arguments)]
#[pyfunction(signature=(*,workspace_id,run_id,factory_revision,all_beat_count,max_total_cost_microunits,currency,cost_profile_digest,pricing_policy_revision,approval_receipt,at_utc,resolver))]
fn build_factory_paid_budget_authority_v1<'p>(
    workspace_id: &Obj<'p>,
    run_id: &Obj<'p>,
    factory_revision: &Obj<'p>,
    all_beat_count: &Obj<'p>,
    max_total_cost_microunits: &Obj<'p>,
    currency: &Obj<'p>,
    cost_profile_digest: &Obj<'p>,
    pricing_policy_revision: &Obj<'p>,
    approval_receipt: &Obj<'p>,
    at_utc: &Obj<'p>,
    resolver: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let py = workspace_id.py();
    let body = PyDict::new(py);
    body.set_item("contract_version", AUTH_VERSION)?;
    for (k, v) in [
        ("workspace_id", workspace_id),
        ("run_id", run_id),
        ("factory_revision", factory_revision),
        ("all_beat_count", all_beat_count),
        ("max_total_cost_microunits", max_total_cost_microunits),
        ("currency", currency),
        ("cost_profile_digest", cost_profile_digest),
        ("pricing_policy_revision", pricing_policy_revision),
    ] {
        body.set_item(k, v)?;
    }
    body.set_item(
        "paid_calls",
        factory_paid_call_cardinality_v1(all_beat_count)?,
    )?;
    body.set_item(
        "approval_receipt_id",
        approval_receipt.getattr("receipt_id")?,
    )?;
    body.set_item(
        "approval_receipt_digest",
        approval_receipt.getattr("receipt_digest")?,
    )?;
    body.set_item(
        "approval_subject_digest",
        derive_factory_paid_budget_approval_subject_digest_v1(body.as_any())?,
    )?;
    body.set_item(
        "idempotency_key",
        derive_factory_paid_budget_idempotency_key_v1(body.as_any())?,
    )?;
    body.set_item(
        "authority_digest",
        derive_factory_paid_budget_authority_digest_v1(body.as_any())?,
    )?;
    from_verified(
        &py.import(MOD)?.getattr(AUTH)?,
        body.as_any(),
        approval_receipt,
        at_utc,
        resolver,
    )
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    imports(
        m,
        "typing",
        &["Annotated", "Any", "Literal", "Mapping", "Protocol"],
    )?;
    imports(m, "weakref", &["WeakKeyDictionary"])?;
    imports(
        m,
        "pydantic",
        &["BaseModel", "Field", "StringConstraints", "model_validator"],
    )?;
    imports(
        m,
        "hiob_contracts.ares_script_revision_v1",
        &[
            "DigestStr",
            "NonBlankStr",
            "NonNegativeInt",
            "UuidStr",
            "_FROZEN_STRICT",
            "_parse_utc",
            "canonical_contract_digest_v1",
        ],
    )?;
    m.add("FACTORY_PAID_BUDGET_AUTHORITY_VERSION_V1", AUTH_VERSION)?;
    m.add(
        "FACTORY_PAID_BUDGET_APPROVAL_RECEIPT_VERSION_V1",
        APPROVAL_VERSION,
    )?;
    m.add(
        "_registry",
        Py::new(
            py,
            AuthorityRegistry {
                snapshots: m.call_method0("WeakKeyDictionary")?.unbind(),
            },
        )?,
    )?;
    let raw = include_str!("schema/factory_paid_budget_authority_v1.json");
    let specs = schema(m, raw)?;
    for (name, after) in [
        ("FactoryPaidCallCardinalityV1", None),
        (
            AUTH,
            Some(("_bind_paid_authority", wrap_pyfunction!(bind_authority, m)?)),
        ),
        (
            RECEIPT,
            Some(("_bind_receipt", wrap_pyfunction!(bind_receipt, m)?)),
        ),
    ] {
        model(m, &specs, name, after, None)?;
    }
    let builtin = py.import("builtins")?;
    for (name, base) in [
        (PROTOCOL, m.getattr("Protocol")?),
        (VERIFIED, builtin.getattr("object")?),
    ] {
        let ns = PyDict::new(py);
        ns.set_item("__module__", m.name()?)?;
        if name == VERIFIED {
            ns.set_item("__slots__", PyTuple::new(py, ["__weakref__"])?)?;
        }
        let c = builtin.call_method1("type", (name, PyTuple::new(py, [base])?, ns))?;
        m.add(name, c)?;
    }
    macro_rules! export{($($func:ident),*)=>{$(m.add_function(wrap_pyfunction!($func,m)?)?;)*};}
    export!(
        _as_json_dict,
        factory_paid_call_cardinality_v1,
        derive_factory_paid_budget_approval_subject_digest_v1,
        derive_factory_paid_budget_idempotency_key_v1,
        derive_factory_paid_budget_authority_digest_v1,
        derive_factory_paid_budget_approval_receipt_digest_v1,
        _unwrap_verified_factory_paid_budget_authority_v1,
        build_factory_paid_budget_authority_v1
    );
    for (c, k, f, dec) in [
        (
            PROTOCOL,
            "is_current_approval",
            wrap_pyfunction!(protocol_method, m)?,
            None,
        ),
        (
            AUTH,
            "from_verified",
            wrap_pyfunction!(from_verified, m)?,
            Some("classmethod"),
        ),
        (
            RECEIPT,
            "structurally_binds",
            wrap_pyfunction!(structurally_binds, m)?,
            None,
        ),
        (
            RECEIPT,
            "authorizes",
            wrap_pyfunction!(authorizes, m)?,
            None,
        ),
        (
            VERIFIED,
            "__init__",
            wrap_pyfunction!(verified_init, m)?,
            None,
        ),
        (
            VERIFIED,
            "authority",
            wrap_pyfunction!(view, m)?,
            Some("property"),
        ),
        (
            VERIFIED,
            "__setattr__",
            wrap_pyfunction!(reject_set, m)?,
            None,
        ),
        (
            VERIFIED,
            "__delattr__",
            wrap_pyfunction!(reject_delete, m)?,
            None,
        ),
        (
            VERIFIED,
            "__copy__",
            wrap_pyfunction!(reject_copy, m)?,
            None,
        ),
        (
            VERIFIED,
            "__deepcopy__",
            wrap_pyfunction!(reject_deepcopy, m)?,
            None,
        ),
        (
            VERIFIED,
            "__reduce_ex__",
            wrap_pyfunction!(reject_pickle, m)?,
            None,
        ),
        (
            VERIFIED,
            "__repr__",
            wrap_pyfunction!(verified_repr, m)?,
            None,
        ),
    ] {
        let method = instance_method(m, c, k, f.into_any())?;
        let method = if let Some(dec) = dec {
            builtin.call_method1(dec, (method,))?
        } else {
            method
        };
        m.getattr(c)?.setattr(k, method)?;
    }
    crate::typed_fields::finish_exports(m, raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durable_approval_binds_the_immutable_snapshot() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(MOD)?;
            crate::model_cases::check(
                &m,
                include_str!("../tests/native/paid-approval-models.json"),
            )?;
            let wire = py.import("json")?.call_method1(
                "loads",
                (include_str!("../tests/native/paid-approval.json"),),
            )?;
            let value = wire.get_item("authority")?;
            let receipt = m
                .getattr(RECEIPT)?
                .call_method1("model_validate", (wire.get_item("receipt")?,))?;
            let resolver = py.import("unittest.mock")?.getattr("Mock")?.call0()?;
            let current = resolver.getattr("is_current_approval")?;
            let args = PyDict::new(py);
            args.set_item("resolver", &resolver)?;
            args.set_item("at_utc", "2026-08-01T08:00:00Z")?;
            args.set_item("approval_receipt", &receipt)?;
            let mint = m.getattr(AUTH)?.getattr("from_verified")?;
            current.setattr("return_value", false)?;
            assert!(mint.call((&value,), Some(&args)).is_err());
            current.setattr("return_value", true)?;
            let token = mint.call((&value,), Some(&args))?;
            let identity = current.getattr("call_args")?.getattr("kwargs")?;
            for key in ["workspace_id", "run_id", "receipt_id"] {
                assert!(identity.get_item(key)?.eq(receipt.getattr(key)?)?);
            }
            let view = token.getattr("authority")?;
            py.import("builtins")?
                .getattr("object")?
                .call_method1("__setattr__", (&view, "currency", "KRW"))?;
            assert!(token.getattr("authority")?.getattr("currency")?.eq("USD")?);
            for op in ["copy", "deepcopy"] {
                assert!(py.import("copy")?.call_method1(op, (&token,)).is_err());
            }
            assert!(py
                .import("pickle")?
                .call_method1("dumps", (&token,))
                .is_err());
            args.set_item("at_utc", "2026-08-01T10:00:00Z")?;
            current.call_method0("reset_mock")?;
            assert!(mint.call((&value,), Some(&args)).is_err());
            current.call_method0("assert_not_called")?;
            args.set_item("approval_receipt", wire.get_item("receipt")?)?;
            assert!(mint.call((&value,), Some(&args)).is_err());
            Ok(())
        })
        .unwrap()
    }
}
