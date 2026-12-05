use crate::{
    classes::instance_method,
    typed_fields::{field_method, imports, model_with_validators, schema, FieldMethod},
};
use pyo3::{
    exceptions::PyValueError,
    prelude::*,
    types::{PyDict, PyList, PySet, PyTuple},
};
use std::collections::HashSet;
type Obj<'p> = Bound<'p, PyAny>;
const MOD: &str = "hiob_contracts.artemis_product_lock_v1";
const SCOPE: &[&str] = &[
    "workspace_id",
    "run_id",
    "listing_slug",
    "product_id",
    "compile_request_digest",
    "draft_digest",
];
fn check(ok: bool, msg: impl Into<String>) -> PyResult<()> {
    if ok {
        Ok(())
    } else {
        Err(PyValueError::new_err(msg.into()))
    }
}
fn same(a: &Obj<'_>, b: &Obj<'_>, fields: &[&str]) -> PyResult<bool> {
    for k in fields {
        if !a.getattr(*k)?.eq(b.getattr(*k)?)? {
            return Ok(false);
        }
    }
    Ok(true)
}
fn sha<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    value
        .py()
        .import(MOD)?
        .call_method1("sha256_digest", (value,))
}
fn dump<'p>(obj: &Obj<'p>, exclude: &[&str]) -> PyResult<Bound<'p, PyDict>> {
    let kw = PyDict::new(obj.py());
    kw.set_item("mode", "json")?;
    if !exclude.is_empty() {
        kw.set_item("exclude", PySet::new(obj.py(), exclude)?)?;
    }
    Ok(obj
        .call_method("model_dump", (), Some(&kw))?
        .cast_into::<PyDict>()?)
}
fn seal<'p>(cls: &Obj<'p>, payload: &Bound<'p, PyDict>, field: &str) -> PyResult<Obj<'p>> {
    payload.set_item(field, sha(payload.as_any())?)?;
    cls.call((), Some(payload))
}
#[pyfunction]
fn _non_blank(value: &str) -> PyResult<String> {
    check(!value.trim().is_empty(), "string must not be blank")?;
    Ok(value.to_string())
}
#[pyfunction]
fn _opaque(py: Python<'_>, value: &str) -> PyResult<String> {
    check(
        py.import(MOD)?
            .getattr("_OPAQUE_ID")?
            .call_method1("fullmatch", (value,))?
            .is_truthy()?
            && value.split('/').all(|s| !matches!(s, "" | "." | "..")),
        "technical id must use the opaque id grammar",
    )?;
    Ok(value.to_owned())
}
#[pyfunction]
fn _digest<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    value
        .py()
        .import(MOD)?
        .call_method1("assert_digest", (value,))
}
#[pyfunction(signature=(values,*keys))]
fn _without<'p>(values: &Obj<'p>, keys: &Bound<'p, PyTuple>) -> PyResult<Obj<'p>> {
    let d = values.py().get_type::<PyDict>().call1((values,))?;
    for k in keys.iter() {
        d.call_method1("pop", (k, values.py().None()))?;
    }
    Ok(d)
}
#[pyfunction]
fn _require_digest(model: &Obj<'_>, field: &str) -> PyResult<()> {
    check(
        model
            .getattr(field)?
            .eq(sha(dump(model, &[field])?.as_any())?)?,
        format!("{field} does not match payload"),
    )
}
#[pyfunction]
fn _require_result_shape(
    status: &str,
    value: &Obj<'_>,
    error_code: &Obj<'_>,
    success: &str,
) -> PyResult<()> {
    check(
        status != success || !value.is_none() && error_code.is_none(),
        format!("{success} result requires only its value"),
    )?;
    check(
        status != "blocked" || value.is_none() && !error_code.is_none(),
        "blocked result requires only error_code",
    )
}
fn convert<'p>(value: &Obj<'p>, class: Option<&str>) -> PyResult<Obj<'p>> {
    if !value.is_instance_of::<PyList>() {
        return Ok(value.clone());
    }
    let Some(class) = class else {
        return value.py().get_type::<PyTuple>().call1((value,));
    };
    let cls = value.py().import(MOD)?.getattr(class)?;
    let mut out = vec![];
    for x in value.try_iter()? {
        let x = x?;
        out.push(if x.is_instance(&cls)? {
            x
        } else {
            cls.call_method1("model_validate", (x,))?
        })
    }
    Ok(PyTuple::new(value.py(), out)?.into_any())
}
#[pyfunction]
fn tuple_field<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    convert(value, None)
}
#[pyfunction]
fn observations_field<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    convert(value, Some("JanusProductObservationV1"))
}
#[pyfunction]
fn claims_field<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    convert(value, Some("ArtemisClaimV1"))
}
#[pyfunction]
fn obs_fingerprint<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let p = obj.getattr("provenance")?;
    Ok(PyTuple::new(
        obj.py(),
        [
            obj.getattr("kind")?,
            obj.getattr("text")?,
            obj.getattr("evidence_sha256")?,
            p.getattr("source_record_id")?,
            p.getattr("quote")?,
        ],
    )?
    .into_any())
}
#[pyfunction]
fn claim_fingerprint<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let p = obj.getattr("provenance")?;
    let sources = py
        .import("builtins")?
        .call_method1("sorted", (obj.getattr("source_observation_ids")?,))?;
    Ok(PyTuple::new(
        py,
        [
            obj.getattr("text")?,
            obj.getattr("kind")?,
            py.get_type::<PyTuple>().call1((sources,))?,
            obj.getattr("evidence_sha256")?,
            p.getattr("source_record_id")?,
            p.getattr("quote")?,
        ],
    )?
    .into_any())
}
fn unique(obj: &Obj<'_>, attr: &str, id: &str, kind: &str) -> PyResult<()> {
    let rows = obj.getattr(attr)?;
    let ids = PySet::empty(obj.py())?;
    let content = PySet::empty(obj.py())?;
    for row in rows.try_iter()? {
        let row = row?;
        ids.add(row.getattr(id)?)?;
        content.add(row.call_method0("fingerprint")?)?;
    }
    check(
        ids.len() == rows.len()?,
        format!("{attr} {id} values must be unique"),
    )?;
    check(
        content.len() == rows.len()?,
        format!("duplicate {kind} content is forbidden"),
    )
}
#[pyfunction]
fn unique_obs<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    unique(obj, "observations", "observation_id", "observation")?;
    Ok(obj.clone())
}
#[pyfunction]
fn unique_draft<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    unique(obj, "claims", "claim_id", "claim")?;
    let f = obj.getattr("forbidden_claims")?;
    check(
        obj.py().get_type::<PySet>().call1((&f,))?.len()? == f.len()?,
        "duplicate forbidden_claims are forbidden",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn _draft_is_grounded_in(request: &Obj<'_>, draft: &Obj<'_>) -> PyResult<bool> {
    let source = request.getattr("observations")?;
    if !draft
        .getattr("compile_request_digest")?
        .eq(request.getattr("request_digest")?)?
        || !draft
            .getattr("source_observations_digest")?
            .eq(source.getattr("observations_digest")?)?
        || !same(
            draft,
            &source,
            &[
                "workspace_id",
                "run_id",
                "brand_slug",
                "listing_slug",
                "product_id",
                "product_name",
                "product_image_artifact_id",
                "product_image_storage_key",
                "product_image_sha256",
            ],
        )?
    {
        return Ok(false);
    }
    let rows = PyDict::new(draft.py());
    let mut required = HashSet::new();
    let mut forbidden = Vec::new();
    for item in source.getattr("observations")?.try_iter()? {
        let item = item?;
        let id = item.getattr("observation_id")?.extract::<String>()?;
        rows.set_item(&id, &item)?;
        match item.getattr("kind")?.extract::<String>()?.as_str() {
            "product_fact" | "social_proof" => {
                required.insert(id);
            }
            "forbidden_claim" => {
                let text = item.getattr("text")?.extract::<String>()?;
                if !forbidden.contains(&text) {
                    forbidden.push(text);
                }
            }
            _ => {}
        }
    }
    let mut used = HashSet::new();
    for c in draft.getattr("claims")?.try_iter()? {
        let c = c?;
        let ids = c.getattr("source_observation_ids")?;
        if ids.len()? != 1 {
            return Ok(false);
        }
        let id = ids.get_item(0)?.extract::<String>()?;
        let Some(item) = rows.get_item(&id)? else {
            return Ok(false);
        };
        if !used.insert(id)
            || !same(
                &item,
                &c,
                &[
                    "kind",
                    "text",
                    "evidence_artifact_id",
                    "evidence_sha256",
                    "provenance",
                ],
            )?
        {
            return Ok(false);
        }
    }
    Ok(used == required
        && draft
            .getattr("forbidden_claims")?
            .eq(PyTuple::new(draft.py(), forbidden)?)?)
}
fn names<'p>(obj: &Obj<'p>, keys: &[&str]) -> PyResult<Bound<'p, PyDict>> {
    let out = PyDict::new(obj.py());
    for k in keys {
        out.set_item(k, obj.getattr(*k)?)?;
    }
    Ok(out)
}
fn build_content<'p>(
    cls: &Obj<'p>,
    content: &str,
    values: &Bound<'p, PyDict>,
    field: &str,
) -> PyResult<Obj<'p>> {
    let args = values.copy()?;
    args.call_method1("pop", (field, cls.py().None()))?;
    let m = cls
        .py()
        .import(MOD)?
        .getattr(content)?
        .call((), Some(&args))?;
    seal(cls, &dump(&m, &[])?, field)
}
#[pyfunction(signature=(cls,**values))]
fn obs_build<'p>(cls: &Obj<'p>, values: Option<&Bound<'p, PyDict>>) -> PyResult<Obj<'p>> {
    build_content(
        cls,
        "_JanusObservationsContent",
        values.unwrap_or(&PyDict::new(cls.py())),
        "observations_digest",
    )
}
#[pyfunction(signature=(cls,**values))]
fn draft_build<'p>(cls: &Obj<'p>, values: Option<&Bound<'p, PyDict>>) -> PyResult<Obj<'p>> {
    build_content(
        cls,
        "_ProductLockDraftContent",
        values.unwrap_or(&PyDict::new(cls.py())),
        "draft_digest",
    )
}
#[pyfunction(signature=(cls,*,observations))]
fn compile_build<'p>(cls: &Obj<'p>, observations: &Obj<'p>) -> PyResult<Obj<'p>> {
    let payload = PyDict::new(cls.py());
    payload.set_item("contract_version", "ArtemisCompileRequest.v1")?;
    payload.set_item("observations", dump(observations, &[])?)?;
    seal(cls, &payload, "request_digest")
}
#[pyfunction]
fn compiled<'p>(cls: &Obj<'p>, request: &Obj<'p>, draft: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(
        _draft_is_grounded_in(request, draft)?,
        "draft claims are not grounded in compile request",
    )?;
    let kw = names(request, &["request_digest"])?;
    kw.set_item("status", "compiled")?;
    kw.set_item("draft", draft)?;
    cls.call((), Some(&kw))
}
#[pyfunction]
fn blocked<'p>(cls: &Obj<'p>, request_digest: &Obj<'p>, error_code: &Obj<'p>) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(cls.py());
    kw.set_item("status", "blocked")?;
    kw.set_item("request_digest", request_digest)?;
    kw.set_item("error_code", error_code)?;
    cls.call((), Some(&kw))
}
#[pyfunction]
fn compile_shape<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let draft = obj.getattr("draft")?;
    _require_result_shape(
        &obj.getattr("status")?.extract::<String>()?,
        &draft,
        &obj.getattr("error_code")?,
        "compiled",
    )?;
    check(
        draft.is_none()
            || draft
                .getattr("compile_request_digest")?
                .eq(obj.getattr("request_digest")?)?,
        "draft compile_request_digest must match result",
    )?;
    Ok(obj.clone())
}
#[pyfunction(signature=(cls,*,receipt_id,draft,approver_account_id,environment,state_revision))]
fn receipt_build<'p>(
    cls: &Obj<'p>,
    receipt_id: &Obj<'p>,
    draft: &Obj<'p>,
    approver_account_id: &Obj<'p>,
    environment: &Obj<'p>,
    state_revision: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let kw = names(draft, SCOPE)?;
    for (k, v) in [
        ("receipt_id", receipt_id),
        ("approver_account_id", approver_account_id),
        ("environment", environment),
        ("state_revision", state_revision),
    ] {
        kw.set_item(k, v)?;
    }
    build_content(cls, "_ApprovalReceiptContent", &kw, "receipt_digest")
}
#[pyfunction]
fn structurally_binds(obj: &Obj<'_>, draft: &Obj<'_>) -> PyResult<bool> {
    Ok(obj
        .getattr("receipt_digest")?
        .eq(sha(dump(obj, &["receipt_digest"])?.as_any())?)?
        && same(obj, draft, SCOPE)?)
}
#[pyfunction(signature=(obj,draft,*,resolver))]
fn receipt_authorizes(obj: &Obj<'_>, draft: &Obj<'_>, resolver: &Obj<'_>) -> PyResult<bool> {
    if !structurally_binds(obj, draft)? {
        return Ok(false);
    }
    let kw = names(
        obj,
        &[
            "receipt_id",
            "receipt_digest",
            "workspace_id",
            "run_id",
            "listing_slug",
            "product_id",
            "compile_request_digest",
            "draft_digest",
            "approver_account_id",
            "state_revision",
        ],
    )?;
    Ok(resolver
        .call_method("is_current_approval", (), Some(&kw))?
        .is(pyo3::types::PyBool::new(obj.py(), true)))
}
#[pyfunction]
fn receipt_binds<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(
        structurally_binds(&obj.getattr("approval_receipt")?, &obj.getattr("draft")?)?,
        "approval receipt does not bind draft",
    )?;
    Ok(obj.clone())
}
#[pyfunction(signature=(cls,*,draft,approval_receipt))]
fn seal_build<'p>(cls: &Obj<'p>, draft: &Obj<'p>, approval_receipt: &Obj<'p>) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(cls.py());
    kw.set_item("draft", draft)?;
    kw.set_item("approval_receipt", approval_receipt)?;
    build_content(cls, "_SealRequestContent", &kw, "request_digest")
}
#[pyfunction(signature=(obj,*,resolver))]
fn request_authorizes(obj: &Obj<'_>, resolver: &Obj<'_>) -> PyResult<bool> {
    receipt_authorizes(
        &obj.getattr("approval_receipt")?,
        &obj.getattr("draft")?,
        resolver,
    )
}
#[pyfunction]
fn reconstructed_draft<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let m = py.import(MOD)?;
    let args = PyDict::new(py);
    args.set_item("mode", "json")?;
    args.set_item(
        "include",
        py.get_type::<PySet>().call1((m
            .getattr("_ProductLockDraftContent")?
            .getattr("model_fields")?,))?,
    )?;
    let fields = obj
        .call_method("model_dump", (), Some(&args))?
        .cast_into::<PyDict>()?;
    fields.set_item("contract_version", "ProductElementLockDraft.v1")?;
    fields.set_item("draft_digest", obj.getattr("draft_digest")?)?;
    m.getattr("ProductElementLockDraftV1")?
        .call((), Some(&fields))
}
#[pyfunction]
fn lock_valid<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(
        structurally_binds(
            &obj.getattr("approval_receipt")?,
            &reconstructed_draft(obj)?,
        )?,
        "approval receipt does not bind product element lock",
    )?;
    _require_digest(obj, "lock_digest")?;
    Ok(obj.clone())
}
#[pyfunction(signature=(cls,request,*,resolver))]
fn from_verified<'p>(cls: &Obj<'p>, request: &Obj<'p>, resolver: &Obj<'p>) -> PyResult<Obj<'p>> {
    let m = cls.py().import(MOD)?;
    let typed = m.getattr("ArtemisSealRequestV1")?;
    check(
        request.is_instance(&typed)?,
        "approval receipt is not current",
    )?;
    let request = typed.call_method1("model_validate", (dump(request, &[])?,))?;
    check(
        request_authorizes(&request, resolver)?,
        "approval receipt is not current",
    )?;
    let args = dump(&request.getattr("draft")?, &["contract_version"])?;
    args.set_item("contract_version", "ProductElementLock.v1")?;
    args.set_item(
        "approval_receipt",
        dump(&request.getattr("approval_receipt")?, &[])?,
    )?;
    seal(cls, &args, "lock_digest")
}
#[pyfunction(signature=(obj,*,resolver))]
fn lock_authorizes(obj: &Obj<'_>, resolver: &Obj<'_>) -> PyResult<bool> {
    receipt_authorizes(
        &obj.getattr("approval_receipt")?,
        &reconstructed_draft(obj)?,
        resolver,
    )
}
fn request_for_lock<'p>(lock: &Obj<'p>) -> PyResult<Obj<'p>> {
    seal_build(
        &lock.py().import(MOD)?.getattr("ArtemisSealRequestV1")?,
        &reconstructed_draft(lock)?,
        &lock.getattr("approval_receipt")?,
    )
}
#[pyfunction]
fn seal_shape<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let lock = obj.getattr("lock")?;
    _require_result_shape(
        &obj.getattr("status")?.extract::<String>()?,
        &lock,
        &obj.getattr("error_code")?,
        "sealed",
    )?;
    check(
        lock.is_none()
            || request_for_lock(&lock)?
                .getattr("request_digest")?
                .eq(obj.getattr("request_digest")?)?,
        "sealed result does not bind seal request",
    )?;
    Ok(obj.clone())
}
#[pyfunction(signature=(cls,request,*,resolver))]
fn sealed<'p>(cls: &Obj<'p>, request: &Obj<'p>, resolver: &Obj<'p>) -> PyResult<Obj<'p>> {
    let lock = from_verified(
        &request.py().import(MOD)?.getattr("ProductElementLockV1")?,
        request,
        resolver,
    )?;
    let kw = names(request, &["request_digest"])?;
    kw.set_item("status", "sealed")?;
    kw.set_item("lock", lock)?;
    cls.call((), Some(&kw))
}
#[pyfunction(signature=(obj,request,*,resolver))]
fn seal_authorizes(obj: &Obj<'_>, request: &Obj<'_>, resolver: &Obj<'_>) -> PyResult<bool> {
    let lock = obj.getattr("lock")?;
    Ok(obj.getattr("status")?.eq("sealed")?
        && !lock.is_none()
        && obj
            .getattr("request_digest")?
            .eq(request.getattr("request_digest")?)?
        && request_for_lock(&lock)?.eq(request)?
        && request_authorizes(request, resolver)?)
}
#[pyfunction]
fn check_observations_digest<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    _require_digest(obj, "observations_digest")?;
    Ok(obj.clone())
}
#[pyfunction]
fn check_request_digest<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    _require_digest(obj, "request_digest")?;
    Ok(obj.clone())
}
#[pyfunction]
fn check_draft_digest<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    _require_digest(obj, "draft_digest")?;
    Ok(obj.clone())
}
#[allow(clippy::too_many_arguments)]
#[pyfunction(signature=(obj,*,receipt_id,receipt_digest,workspace_id,run_id,listing_slug,product_id,compile_request_digest,draft_digest,approver_account_id,state_revision))]
fn protocol_method(
    obj: &Obj<'_>,
    receipt_id: &Obj<'_>,
    receipt_digest: &Obj<'_>,
    workspace_id: &Obj<'_>,
    run_id: &Obj<'_>,
    listing_slug: &Obj<'_>,
    product_id: &Obj<'_>,
    compile_request_digest: &Obj<'_>,
    draft_digest: &Obj<'_>,
    approver_account_id: &Obj<'_>,
    state_revision: &Obj<'_>,
) {
    let _ = (
        obj,
        receipt_id,
        receipt_digest,
        workspace_id,
        run_id,
        listing_slug,
        product_id,
        compile_request_digest,
        draft_digest,
        approver_account_id,
        state_revision,
    );
}
#[pyfunction]
fn check_receipt_digest<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    _require_digest(obj, "receipt_digest")?;
    Ok(obj.clone())
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    imports(m, "typing", &["Annotated", "Any", "Literal", "Protocol"])?;
    imports(
        m,
        "pydantic",
        &[
            "AfterValidator",
            "BaseModel",
            "ConfigDict",
            "Field",
            "StringConstraints",
            "field_validator",
            "model_validator",
        ],
    )?;
    imports(
        m,
        "hiob_contracts.factory.digest",
        &["assert_digest", "sha256_digest"],
    )?;
    m.add_function(wrap_pyfunction!(_non_blank, m)?)?;
    m.add_function(wrap_pyfunction!(_opaque, m)?)?;
    m.add_function(wrap_pyfunction!(_digest, m)?)?;
    m.add_function(wrap_pyfunction!(_without, m)?)?;
    m.add_function(wrap_pyfunction!(_require_digest, m)?)?;
    m.add_function(wrap_pyfunction!(_require_result_shape, m)?)?;
    m.add_function(wrap_pyfunction!(_draft_is_grounded_in, m)?)?;
    let py = m.py();
    m.add("re", py.import("re")?)?;
    m.add(
        "_OPAQUE_ID",
        m.getattr("re")?
            .call_method1("compile", (r"^[A-Za-z0-9][A-Za-z0-9._/-]{0,254}$",))?,
    )?;
    for k in ["_digest", "_non_blank", "_opaque"] {
        m.add(
            format!("_after{k}"),
            m.call_method1("AfterValidator", (m.getattr(k)?,))?,
        )?;
    }
    let ns = PyDict::new(py);
    ns.set_item("__module__", m.name()?)?;
    ns.set_item(
        "__doc__",
        "Durable Star authority required before Artemis may seal.",
    )?;
    m.add(
        "ArtemisApprovalResolverV1",
        py.import("builtins")?.call_method1(
            "type",
            (
                "ArtemisApprovalResolverV1",
                PyTuple::new(py, [m.getattr("Protocol")?])?,
                ns,
            ),
        )?,
    )?;
    let raw = include_str!("schema/artemis_product_lock_v1.json");
    let specs = schema(m, raw)?;
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "_StrictModel", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "ObservationProvenanceV1", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "_EvidenceItem", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "JanusProductObservationV1", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "_ProductScope", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "_JanusObservationsContent",
            &validators,
            "_to_observations",
            &["observations"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(observations_field, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "_JanusObservationsContent",
            Some(("_unique_observations", wrap_pyfunction!(unique_obs, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "JanusProductObservationsV1",
            Some((
                "_valid_digest",
                wrap_pyfunction!(check_observations_digest, m)?,
            )),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "ArtemisCompileRequestV1",
            Some(("_valid_digest", wrap_pyfunction!(check_request_digest, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "ArtemisClaimV1",
            &validators,
            "_to_source_ids",
            &["source_observation_ids"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(tuple_field, m)?,
        )?;
        model_with_validators(m, &specs, "ArtemisClaimV1", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "_ProductLockDraftContent",
            &validators,
            "_to_claims",
            &["claims"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(claims_field, m)?,
        )?;
        field_method(
            m,
            "_ProductLockDraftContent",
            &validators,
            "_to_forbidden",
            &["forbidden_claims"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(tuple_field, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "_ProductLockDraftContent",
            Some(("_unique_content", wrap_pyfunction!(unique_draft, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "ProductElementLockDraftV1",
            Some(("_valid_digest", wrap_pyfunction!(check_draft_digest, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "ArtemisCompileResultV1",
            Some(("_one_shape", wrap_pyfunction!(compile_shape, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "_ApprovalReceiptContent", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "ArtemisApprovalReceiptV1",
            Some(("_valid_digest", wrap_pyfunction!(check_receipt_digest, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "_SealRequestContent",
            Some(("_bind_receipt", wrap_pyfunction!(receipt_binds, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "ArtemisSealRequestV1",
            Some(("_valid_digest", wrap_pyfunction!(check_request_digest, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "ProductElementLockV1",
            Some(("_valid", wrap_pyfunction!(lock_valid, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "ArtemisSealResultV1",
            Some(("_one_shape", wrap_pyfunction!(seal_shape, m)?)),
            &validators,
        )?;
    }
    for (c, n, f, class) in [
        (
            "JanusProductObservationV1",
            "fingerprint",
            wrap_pyfunction!(obs_fingerprint, m)?,
            false,
        ),
        (
            "JanusProductObservationsV1",
            "build",
            wrap_pyfunction!(obs_build, m)?,
            true,
        ),
        (
            "ArtemisCompileRequestV1",
            "build",
            wrap_pyfunction!(compile_build, m)?,
            true,
        ),
        (
            "ArtemisClaimV1",
            "fingerprint",
            wrap_pyfunction!(claim_fingerprint, m)?,
            false,
        ),
        (
            "ProductElementLockDraftV1",
            "build",
            wrap_pyfunction!(draft_build, m)?,
            true,
        ),
        (
            "ArtemisCompileResultV1",
            "compiled",
            wrap_pyfunction!(compiled, m)?,
            true,
        ),
        (
            "ArtemisCompileResultV1",
            "blocked",
            wrap_pyfunction!(blocked, m)?,
            true,
        ),
        (
            "ArtemisApprovalResolverV1",
            "is_current_approval",
            wrap_pyfunction!(protocol_method, m)?,
            false,
        ),
        (
            "ArtemisApprovalReceiptV1",
            "build",
            wrap_pyfunction!(receipt_build, m)?,
            true,
        ),
        (
            "ArtemisApprovalReceiptV1",
            "structurally_binds",
            wrap_pyfunction!(structurally_binds, m)?,
            false,
        ),
        (
            "ArtemisApprovalReceiptV1",
            "authorizes",
            wrap_pyfunction!(receipt_authorizes, m)?,
            false,
        ),
        (
            "ArtemisSealRequestV1",
            "build",
            wrap_pyfunction!(seal_build, m)?,
            true,
        ),
        (
            "ArtemisSealRequestV1",
            "authorizes",
            wrap_pyfunction!(request_authorizes, m)?,
            false,
        ),
        (
            "ProductElementLockV1",
            "from_verified",
            wrap_pyfunction!(from_verified, m)?,
            true,
        ),
        (
            "ProductElementLockV1",
            "_reconstructed_draft",
            wrap_pyfunction!(reconstructed_draft, m)?,
            false,
        ),
        (
            "ProductElementLockV1",
            "authorizes",
            wrap_pyfunction!(lock_authorizes, m)?,
            false,
        ),
        (
            "ArtemisSealResultV1",
            "sealed",
            wrap_pyfunction!(sealed, m)?,
            true,
        ),
        (
            "ArtemisSealResultV1",
            "blocked",
            wrap_pyfunction!(blocked, m)?,
            true,
        ),
        (
            "ArtemisSealResultV1",
            "authorizes",
            wrap_pyfunction!(seal_authorizes, m)?,
            false,
        ),
    ] {
        let method = instance_method(m, c, n, f.into_any())?;
        let method = if class {
            py.import("builtins")?
                .call_method1("classmethod", (method,))?
        } else {
            method
        };
        m.getattr(c)?.setattr(n, method)?;
    }
    crate::typed_fields::finish_exports(m, raw)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn real_approval_and_grounded_product_content() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(MOD)?;
            crate::model_cases::check(
                &m,
                include_str!("../tests/native/artemis-product-models.json"),
            )?;
            let fixtures = py.import("json")?.call_method1(
                "loads",
                (include_str!(
                    "../tests/native/artemis-product-approval.json"
                ),),
            )?;
            let parse = |key: &str, name: &str| {
                m.getattr(name)?
                    .call_method1("model_validate", (fixtures.get_item(key)?,))
            };
            let request = parse("compile_request", "ArtemisCompileRequestV1")?;
            let draft = parse("draft", "ProductElementLockDraftV1")?;
            let receipt = parse("receipt", "ArtemisApprovalReceiptV1")?;
            assert!(_draft_is_grounded_in(&request, &draft)?);
            let comp = m
                .getattr("ArtemisCompileResultV1")?
                .call_method1("compiled", (&request, &draft))?;
            assert!(comp.getattr("status")?.eq("compiled")?);
            let seal = seal_build(&m.getattr("ArtemisSealRequestV1")?, &draft, &receipt)?;
            let resolver = py.import("unittest.mock")?.call_method0("Mock")?;
            let lookup = resolver.getattr("is_current_approval")?;
            lookup.setattr("return_value", "false")?;
            assert!(!receipt_authorizes(&receipt, &draft, &resolver)?);
            assert!(from_verified(&m.getattr("ProductElementLockV1")?, &seal, &resolver).is_err());
            lookup.setattr("return_value", true)?;
            let result = sealed(&m.getattr("ArtemisSealResultV1")?, &seal, &resolver)?;
            assert!(seal_authorizes(&result, &seal, &resolver)?);
            let scope = lookup.getattr("call_args")?.getattr("kwargs")?;
            for key in [
                "workspace_id",
                "run_id",
                "receipt_digest",
                "approver_account_id",
                "state_revision",
            ] {
                assert!(scope.get_item(key)?.eq(receipt.getattr(key)?)?);
            }
            let args = PyDict::new(py);
            let changed = PyDict::new(py);
            changed.set_item("workspace_id", "other")?;
            args.set_item("update", changed)?;
            let wrong = draft.call_method("model_copy", (), Some(&args))?;
            lookup.call_method0("reset_mock")?;
            assert!(!receipt_authorizes(&receipt, &wrong, &resolver)?);
            lookup.call_method0("assert_not_called")?;
            let opts = PyDict::new(py);
            let delta = PyDict::new(py);
            delta.set_item("draft", wrong)?;
            opts.set_item("update", delta)?;
            let invalid = seal.call_method("model_copy", (), Some(&opts))?;
            assert!(
                from_verified(&m.getattr("ProductElementLockV1")?, &invalid, &resolver).is_err()
            );
            lookup.call_method0("assert_not_called")?;
            Ok(())
        })
        .unwrap()
    }
}
