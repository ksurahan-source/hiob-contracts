use crate::classes::{frozen_classes, instance_method, literal};
use pyo3::{
    exceptions::{PyKeyError, PyTypeError, PyValueError},
    prelude::*,
    types::{PyBool, PyDict, PyFrozenSet, PyList, PySet, PyString, PyTuple},
};
type Obj<'p> = Bound<'p, PyAny>;
const MOD: &str = "hiob_contracts.visual_materialization";
const V1: &str = "visual-materialization.v1";
const V2: &str = "visual-materialization.v2";
const PLAN1: &str = "BeatFramePlanV1";
const PLAN2: &str = "BeatFramePlanV2";
const REF: &str = "PlannedReferenceV1";
const SNAP: &str = "ReferenceSnapshotV1";
const REQ2: &str = "VisualMaterializationRequestV2";
fn cls<'p>(py: Python<'p>, name: &str) -> PyResult<Obj<'p>> {
    py.import(MOD)?.getattr(name)
}
fn check(ok: bool, msg: impl Into<String>) -> PyResult<()> {
    if ok {
        Ok(())
    } else {
        Err(PyValueError::new_err(msg.into()))
    }
}
fn note(e: &Bound<'_, PyList>, bad: bool, msg: impl Into<String>) -> PyResult<()> {
    if bad {
        e.append(msg.into())?;
    }
    Ok(())
}
fn mapping(v: &Obj<'_>) -> PyResult<bool> {
    v.is_instance(&cls(v.py(), "Mapping")?)
}
fn sha<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    cls(v.py(), "sha256_digest")?.call1((v,))
}
fn digest(v: &Obj<'_>) -> PyResult<bool> {
    cls(v.py(), "is_digest")?.call1((v,))?.is_truthy()
}
fn put<'p>(obj: &Obj<'p>, fields: &[&str]) -> PyResult<Bound<'p, PyDict>> {
    let d = PyDict::new(obj.py());
    for k in fields {
        d.set_item(k, obj.getattr(*k)?)?;
    }
    Ok(d)
}
fn copydict<'p>(v: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    Ok(v.py()
        .get_type::<PyDict>()
        .call1((v,))?
        .cast_into::<PyDict>()?)
}
fn tuple<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    v.py().get_type::<PyTuple>().call1((v,))
}
fn get<'p>(v: &Obj<'p>, k: &str) -> PyResult<Obj<'p>> {
    v.call_method1("get", (k,))
}
fn set(obj: &Obj<'_>, k: &str, v: &Obj<'_>) -> PyResult<()> {
    obj.py()
        .import("builtins")?
        .getattr("object")?
        .call_method1("__setattr__", (obj, k, v))?;
    Ok(())
}
#[pyfunction]
fn frozen_init(obj: &Obj<'_>, value: &Obj<'_>) -> PyResult<()> {
    set(obj, "_items", &tuple(&value.call_method0("items")?)?)
}
#[pyfunction]
fn frozen_get<'p>(obj: &Obj<'p>, key: &Obj<'p>) -> PyResult<Obj<'p>> {
    for pair in obj.getattr("_items")?.try_iter()? {
        let p = pair?;
        if p.get_item(0)?.eq(key)? {
            return p.get_item(1);
        }
    }
    Err(PyKeyError::new_err(key.clone().unbind()))
}
#[pyfunction]
fn frozen_iter<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let keys = PyList::empty(obj.py());
    for x in obj.getattr("_items")?.try_iter()? {
        keys.append(x?.get_item(0)?)?;
    }
    obj.py().import("builtins")?.call_method1("iter", (keys,))
}
#[pyfunction]
fn frozen_len(obj: &Obj<'_>) -> PyResult<usize> {
    obj.getattr("_items")?.len()
}
#[pyfunction]
fn frozen_repr<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyString>> {
    copydict(&obj.getattr("_items")?)?.repr()
}
#[pyfunction]
fn frozen_eq(obj: &Obj<'_>, other: &Obj<'_>) -> PyResult<bool> {
    Ok(mapping(other)? && copydict(&obj.getattr("_items")?)?.eq(copydict(other)?)?)
}
#[pyfunction]
fn frozen_set(_obj: &Obj<'_>, _name: &Obj<'_>, _value: &Obj<'_>) -> PyResult<()> {
    Err(PyTypeError::new_err(
        "frozen JSON mapping cannot be mutated",
    ))
}
fn memoize(obj: &Obj<'_>, memo: &Obj<'_>, value: &Obj<'_>) -> PyResult<()> {
    memo.set_item(
        obj.py().import("builtins")?.call_method1("id", (obj,))?,
        value,
    )
}
#[pyfunction]
fn frozen_copy<'p>(obj: &Obj<'p>, memo: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let d = PyDict::new(py);
    for row in obj.getattr("_items")?.try_iter()? {
        let r = row?;
        d.set_item(
            r.get_item(0)?,
            cls(py, "deepcopy")?.call1((r.get_item(1)?, memo))?,
        )?;
    }
    memoize(obj, memo, &d)?;
    Ok(d.into_any())
}
#[pyfunction]
fn frozen_reduce<'p>(
    obj: &Obj<'p>,
) -> PyResult<(Bound<'p, pyo3::types::PyType>, (Bound<'p, PyDict>,))> {
    Ok((obj.get_type(), (copydict(&obj.getattr("_items")?)?,)))
}
fn tree<'p>(value: &Obj<'p>, freeze: bool) -> PyResult<Obj<'p>> {
    let py = value.py();
    if mapping(value)? {
        let d = PyDict::new(py);
        for row in value.call_method0("items")?.try_iter()? {
            let r = row?;
            d.set_item(r.get_item(0)?, tree(&r.get_item(1)?, freeze)?)?;
        }
        return if freeze {
            cls(py, "_FrozenJsonMapping")?.call1((d,))
        } else {
            Ok(d.into_any())
        };
    }
    let set = value.is_instance_of::<PySet>() || value.is_instance_of::<PyFrozenSet>();
    if set || value.is_instance_of::<PyList>() || value.is_instance_of::<PyTuple>() {
        let values = value
            .try_iter()?
            .map(|v| tree(&v?, freeze))
            .collect::<PyResult<Vec<_>>>()?;
        if !freeze {
            return Ok(PyList::new(py, values)?.into_any());
        }
        if set {
            return Ok(PyFrozenSet::new(py, values)?.into_any());
        }
        return Ok(PyTuple::new(py, values)?.into_any());
    }
    cls(py, "deepcopy")?.call1((value,))
}
#[pyfunction]
fn _deep_freeze<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    tree(value, true)
}
#[pyfunction]
fn _deep_thaw<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    tree(value, false)
}
#[pyfunction]
fn _extra_forbid_dataclass_mapping<'p>(
    value: &Obj<'p>,
    model: &Obj<'p>,
    label: &str,
) -> PyResult<Bound<'p, PyDict>> {
    let fields = model.getattr("__dataclass_fields__")?;
    let extra = PyList::empty(value.py());
    for k in value.try_iter()? {
        let k = k?;
        if !fields.contains(&k)? {
            extra.append(k)?;
        }
    }
    if !extra.is_empty() {
        extra.call_method0("sort")?;
        return Err(PyValueError::new_err(format!(
            "unexpected {label} fields: {}",
            PyString::new(value.py(), ", ").call_method1("join", (extra,))?
        )));
    }
    copydict(value)
}
#[pyfunction]
fn as_dict<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    cls(obj.py(), "asdict")?.call1((obj,))
}
#[pyfunction]
fn ref_validate<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyList>> {
    let e = PyList::empty(obj.py());
    for k in ["workspace_id", "master_id", "storage_key", "subject_id"] {
        let v = obj.getattr(k)?;
        note(
            &e,
            !v.is_truthy()? || !v.str()?.call_method0("strip")?.is_truthy()?,
            format!("{k} is required"),
        )?;
    }
    note(&e, obj.getattr("version")?.lt(1)?, "version must be >= 1")?;
    note(
        &e,
        !obj.getattr("approval_status")?.eq("approved")?,
        "reference must be approved",
    )?;
    note(
        &e,
        !digest(&obj.getattr("content_digest")?)?,
        "content_digest must be a sha256 digest",
    )?;
    let kind = obj.getattr("ref_kind")?;
    let owner = obj.getattr("owner")?;
    note(
        &e,
        kind.eq("character")? && !owner.eq("parzifal")?,
        "character references must be owned by parzifal",
    )?;
    note(
        &e,
        (kind.eq("product")? || kind.eq("evidence")?) && !owner.eq("artemis")?,
        "product/evidence references must be owned by artemis",
    )?;
    Ok(e)
}
#[pyfunction]
fn ref_from<'p>(cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let fields = cls.getattr("__dataclass_fields__")?;
    let kw = PyDict::new(cls.py());
    for (k, v) in copydict(value)? {
        if fields.contains(&k)? {
            kw.set_item(k, v)?;
        }
    }
    cls.call((), Some(&kw))
}
#[pyfunction]
fn role_from<'p>(cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    cls.call((), Some(&copydict(value)?))
}
fn roles<'p>(obj: &Obj<'p>, kind: &str) -> PyResult<Obj<'p>> {
    let mut out = vec![];
    for role in obj.getattr("roles")?.try_iter()? {
        let role = role?;
        if role.getattr("requirement")?.eq(kind)? {
            out.push(role)
        }
    }
    Ok(PyTuple::new(obj.py(), out)?.into_any())
}
#[pyfunction]
fn required_roles<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    roles(obj, "required")
}
#[pyfunction]
fn forbidden_roles<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    roles(obj, "forbidden")
}
#[pyfunction]
fn cast_validate<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyList>> {
    let e = PyList::empty(obj.py());
    let seen = PySet::empty(obj.py())?;
    for r in obj.getattr("roles")?.try_iter()? {
        let r = r?;
        let name = r.getattr("role")?;
        note(&e, seen.contains(&name)?, format!("duplicate role: {name}"))?;
        seen.add(&name)?;
        note(
            &e,
            !r.getattr("requirement")?.eq("forbidden")?
                && !r
                    .getattr("subject_id")?
                    .call_method0("strip")?
                    .is_truthy()?,
            format!("{name}.subject_id is required"),
        )?;
    }
    Ok(e)
}
fn typed<'p>(value: &Obj<'p>, name: &str) -> PyResult<Obj<'p>> {
    let c = cls(value.py(), name)?;
    if value.is_instance(&c)? {
        Ok(value.clone())
    } else {
        c.call_method1("from_dict", (value,))
    }
}
fn members<'p>(d: &Obj<'p>, k: &str, c: &str) -> PyResult<Obj<'p>> {
    let raw = d.call_method1("get", (k, PyTuple::empty(d.py())))?;
    let values = raw
        .try_iter()?
        .map(|v| typed(&v?, c))
        .collect::<PyResult<Vec<_>>>()?;
    Ok(PyTuple::new(d.py(), values)?.into_any())
}
#[pyfunction]
fn cast_from<'p>(cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let kw = PyDict::new(py);
    kw.set_item(
        "beat_index",
        py.get_type::<pyo3::types::PyInt>()
            .call1((value.get_item("beat_index")?,))?,
    )?;
    kw.set_item("render_mode", value.get_item("render_mode")?.str()?)?;
    kw.set_item("roles", members(value, "roles", "CastRoleIntentV1")?)?;
    cls.call((), Some(&kw))
}
#[pyfunction]
fn planned_from<'p>(cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(cls.py());
    kw.set_item("role", value.get_item("role")?)?;
    kw.set_item("required", value.get_item("required")?.is_truthy()?)?;
    kw.set_item("snapshot", typed(&value.get_item("snapshot")?, SNAP)?)?;
    cls.call((), Some(&kw))
}
#[pyfunction]
fn ref_errors<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyList>> {
    let py = obj.py();
    let e = PyList::empty(py);
    let seen = PySet::empty(py)?;
    let rows = obj.getattr("ordered_refs")?;
    let mut foreign = false;
    for r in rows.try_iter()? {
        let snap = r?.getattr("snapshot")?;
        seen.add(snap.getattr("storage_key")?)?;
        foreign |= !snap
            .getattr("workspace_id")?
            .eq(obj.getattr("workspace_id")?)?;
    }
    note(
        &e,
        seen.len() != rows.len()?,
        "ordered_refs contains duplicate storage keys",
    )?;
    note(&e, foreign, "cross-workspace reference")?;
    for r in rows.try_iter()? {
        let r = r?;
        for err in r
            .getattr("snapshot")?
            .call_method0("validate")?
            .try_iter()?
        {
            e.append(format!("{}: {}", r.getattr("role")?, err?))?;
        }
    }
    Ok(e)
}
#[pyfunction]
fn plan_payload<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = obj.call_method0("to_dict")?;
    d.call_method1("pop", ("plan_digest", obj.py().None()))?;
    Ok(d)
}
#[pyfunction]
fn plan1_valid<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyList>> {
    let e = PyList::empty(obj.py());
    note(
        &e,
        !obj.getattr("run_id")?.is_truthy()? || !obj.getattr("workspace_id")?.is_truthy()?,
        "run_id and workspace_id are required",
    )?;
    note(
        &e,
        !digest(&obj.getattr("shot_list_digest")?)?,
        "shot_list_digest must be a sha256 digest",
    )?;
    note(
        &e,
        !obj.getattr("provider")?.eq("seedream")? || !obj.getattr("model")?.eq("seedream-5-pro")?,
        "V1 materialization engine must be seedream-5-pro",
    )?;
    note(
        &e,
        !obj.getattr("prompt")?.call_method0("strip")?.is_truthy()?,
        "compiled prompt is required",
    )?;
    note(
        &e,
        !obj.getattr("prompt_constitution_version")?
            .call_method0("strip")?
            .is_truthy()?,
        "prompt_constitution_version is required",
    )?;
    let shot = obj.getattr("shot")?;
    note(
        &e,
        !shot.is_instance_of::<PyDict>()
            || !get(&shot, "beat_index")?.eq(obj.getattr("beat_index")?)?,
        "shot must contain the matching beat_index",
    )?;
    note(
        &e,
        !obj.getattr("lock_policy")?.eq("hard_fail")?,
        "V1 lock_policy must be hard_fail",
    )?;
    let max = obj.getattr("max_refs")?;
    note(&e, max.lt(1)? || max.gt(5)?, "max_refs must be 1..5")?;
    note(
        &e,
        max.lt(obj.getattr("ordered_refs")?.len()?)?,
        "ordered_refs exceeds max_refs",
    )?;
    e.call_method1("extend", (ref_errors(obj)?,))?;
    note(
        &e,
        !obj.getattr("plan_digest")?.eq(sha(&plan_payload(obj)?)?)?,
        "plan_digest does not match plan payload",
    )?;
    Ok(e)
}
#[pyfunction(signature=(cls,**values))]
fn plan_create<'p>(cls: &Obj<'p>, values: Option<&Bound<'p, PyDict>>) -> PyResult<Obj<'p>> {
    let d = values.unwrap_or(&PyDict::new(cls.py())).copy()?;
    if d.contains("plan_digest")? {
        return Err(PyTypeError::new_err(
            "multiple values for keyword argument 'plan_digest'",
        ));
    }
    d.set_item("plan_digest", "")?;
    let draft = cls.call((), Some(&d))?;
    let d = draft.call_method0("to_dict")?.cast_into::<PyDict>()?;
    d.set_item("ordered_refs", draft.getattr("ordered_refs")?)?;
    d.set_item("plan_digest", sha(&draft.call_method0("digest_payload")?)?)?;
    cls.call((), Some(&d))
}
#[pyfunction]
fn plan1_from<'p>(cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = copydict(value)?;
    d.set_item("ordered_refs", members(value, "ordered_refs", REF)?)?;
    cls.call((), Some(&d))
}
#[pyfunction]
fn post_init(obj: &Obj<'_>) -> PyResult<()> {
    for k in ["visual_policy", "shot"] {
        set(obj, k, &_deep_freeze(&obj.getattr(k)?)?)?;
    }
    set(obj, "ordered_refs", &tuple(&obj.getattr("ordered_refs")?)?)
}
#[pyfunction]
fn plan_copy<'p>(obj: &Obj<'p>, memo: &Obj<'p>) -> PyResult<Obj<'p>> {
    let copied = obj
        .get_type()
        .call_method1("from_dict", (obj.call_method0("to_dict")?,))?;
    memoize(obj, memo, &copied)?;
    Ok(copied)
}
#[pyfunction]
fn plan2_valid<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyList>> {
    let d = put(
        obj,
        &[
            "run_id",
            "workspace_id",
            "beat_index",
            "shot_list_digest",
            "render_mode",
            "ordered_refs",
            "prompt",
            "prompt_constitution_version",
            "provider",
            "model",
            "width",
            "height",
            "quality",
            "lock_policy",
            "max_refs",
        ],
    )?;
    d.set_item("shot", _deep_thaw(&obj.getattr("shot")?)?)?;
    let plan = cls(obj.py(), PLAN1)?.call_method("create", (), Some(&d))?;
    let e = plan.call_method0("validate")?.cast_into::<PyList>()?;
    note(
        &e,
        !obj.getattr("contract_version")?.eq(V2)?,
        format!("contract_version must be {V2}"),
    )?;
    note(
        &e,
        !digest(&obj.getattr("visual_bridge_digest")?)?,
        "visual_bridge_digest must be a sha256 digest",
    )?;
    let p = obj.getattr("visual_policy")?;
    if !mapping(&p)? || p.len()? != 1 || !p.contains("allow_all_persona")? {
        e.append("visual_policy must contain only allow_all_persona")?
    } else {
        note(
            &e,
            !p.get_item("allow_all_persona")?.is_instance_of::<PyBool>(),
            "visual_policy.allow_all_persona must be a boolean",
        )?
    }
    note(
        &e,
        !obj.getattr("plan_digest")?.eq(sha(&plan_payload(obj)?)?)?,
        "plan_digest does not match plan payload",
    )?;
    Ok(e)
}
fn errors(value: &Obj<'_>, prefix: &str) -> PyResult<()> {
    let e = value.call_method0("validate")?;
    if !e.is_truthy()? {
        return Ok(());
    }
    Err(PyValueError::new_err(format!(
        "{prefix}: {}",
        PyString::new(value.py(), "; ").call_method1("join", (e,))?
    )))
}
#[pyfunction(signature=(cls,plan,*,visual_bridge_digest,visual_policy))]
fn upgrade<'p>(
    cls: &Obj<'p>,
    plan: &Obj<'p>,
    visual_bridge_digest: &Obj<'p>,
    visual_policy: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    errors(plan, "invalid BeatFramePlanV1 cannot be upgraded")?;
    let d = plan.call_method0("to_dict")?.cast_into::<PyDict>()?;
    d.del_item("plan_digest")?;
    d.set_item("ordered_refs", plan.getattr("ordered_refs")?)?;
    d.set_item("visual_bridge_digest", visual_bridge_digest)?;
    d.set_item("visual_policy", visual_policy)?;
    cls.call_method("create", (), Some(&d))
}
#[pyfunction]
fn plan2_from<'p>(class_obj: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    let d = _extra_forbid_dataclass_mapping(value, class_obj, PLAN2)?;
    check(
        get(value, "contract_version")?.eq(V2)?,
        "BeatFramePlanV2 contract_version downgrade",
    )?;
    let refs = cls(py, REF)?;
    let snaps = cls(py, SNAP)?;
    let mut rows = vec![];
    for item in value
        .call_method1("get", ("ordered_refs", PyTuple::empty(py)))?
        .try_iter()?
    {
        let r = item?;
        if r.is_instance(&refs)? {
            rows.push(r);
            continue;
        }
        check(
            mapping(&r)?,
            "BeatFramePlanV2 ordered_ref must be an object",
        )?;
        let r = _extra_forbid_dataclass_mapping(&r, &refs, REF)?;
        check(
            get(&r, "required")?.is_instance_of::<PyBool>(),
            "PlannedReferenceV1.required must be a boolean",
        )?;
        let snap = get(&r, "snapshot")?;
        let snap = if snap.is_instance(&snaps)? {
            snap
        } else {
            check(
                mapping(&snap)?,
                "PlannedReferenceV1.snapshot must be an object",
            )?;
            snaps.call(
                (),
                Some(&_extra_forbid_dataclass_mapping(&snap, &snaps, SNAP)?),
            )?
        };
        r.set_item("snapshot", snap)?;
        rows.push(refs.call((), Some(&r))?);
    }
    d.set_item("ordered_refs", PyTuple::new(py, rows)?)?;
    class_obj.call((), Some(&d))
}
fn nonce(obj: &Obj<'_>, e: &Bound<'_, PyList>) -> PyResult<()> {
    let n = obj.getattr("generation_nonce")?;
    if !n.call_method0("strip")?.is_truthy()? {
        e.append("generation_nonce is required")?;
    } else if let Err(err) = cls(obj.py(), "uuid")?.call_method1("UUID", (n,)) {
        if !err.is_instance_of::<PyValueError>(obj.py())
            && !err.is_instance_of::<PyTypeError>(obj.py())
        {
            return Err(err);
        }
        e.append("generation_nonce must be a UUID")?;
    }
    Ok(())
}
#[pyfunction]
fn req1_valid<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyList>> {
    let e = obj
        .getattr("plan")?
        .call_method0("validate")?
        .cast_into::<PyList>()?;
    nonce(obj, &e)?;
    Ok(e)
}
#[pyfunction]
fn req1_from<'p>(cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = PyDict::new(cls.py());
    d.set_item("plan", typed(&value.get_item("plan")?, PLAN1)?)?;
    d.set_item("generation_nonce", value.get_item("generation_nonce")?)?;
    d.set_item(
        "requires_human_review",
        value
            .call_method1("get", ("requires_human_review", true))?
            .is_truthy()?,
    )?;
    d.set_item(
        "contract_version",
        value.call_method1("get", ("contract_version", V1))?,
    )?;
    cls.call((), Some(&d))
}
#[pyfunction]
fn req2_valid<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyList>> {
    let plan = obj.getattr("plan")?;
    let e = if plan.is_instance(&cls(obj.py(), PLAN2)?)? {
        plan.call_method0("validate")?.cast_into::<PyList>()?
    } else {
        PyList::new(
            obj.py(),
            ["plan must be BeatFramePlanV2; downgrade is forbidden"],
        )?
    };
    note(
        &e,
        !obj.getattr("contract_version")?.eq(V2)?,
        format!("contract_version must be {V2}"),
    )?;
    nonce(obj, &e)?;
    note(
        &e,
        !obj.getattr("requires_human_review")?
            .is_instance_of::<PyBool>(),
        "requires_human_review must be a boolean",
    )?;
    Ok(e)
}
#[pyfunction]
fn _assert_exact_visual_v2_request_fields(value: &Obj<'_>) -> PyResult<()> {
    let py = value.py();
    let actual = py.get_type::<PySet>().call1((value,))?;
    let expected = cls(py, "_VISUAL_V2_REQUEST_FIELDS")?;
    for (a, b, word) in [
        (&actual, &expected, "unexpected"),
        (&expected, &actual, "missing"),
    ] {
        let diff = a.call_method1("difference", (b,))?;
        if diff.is_truthy()? {
            let names = py.import("builtins")?.call_method1("sorted", (diff,))?;
            return Err(PyValueError::new_err(format!(
                "{word} VisualMaterializationRequestV2 fields: {}",
                PyString::new(py, ", ").call_method1("join", (names,))?
            )));
        }
    }
    Ok(())
}
#[pyfunction]
fn _parse_visual_v2_plan<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    check(
        !value.is_instance(&cls(py, PLAN1)?)?,
        "V2 request rejects BeatFramePlanV1 downgrade",
    )?;
    if value.is_instance(&cls(py, PLAN2)?)? {
        return Ok(value.clone());
    }
    check(mapping(value)?, "V2 request requires BeatFramePlanV2 plan")?;
    check(
        value.call_method1("get", ("contract_version",))?.eq(V2)?,
        "V2 request rejects downgraded plan",
    )?;
    cls(py, PLAN2)?
        .call_method1("from_dict", (copydict(value)?,))
        .map_err(|e| {
            if !e.is_instance_of::<PyValueError>(py)
                && !e.is_instance_of::<PyKeyError>(py)
                && !e.is_instance_of::<PyTypeError>(py)
            {
                return e;
            }
            let msg = PyValueError::new_err(format!("invalid BeatFramePlanV2: {}", e.value(py)));
            msg.set_cause(py, Some(e));
            msg
        })
}
#[pyfunction]
fn _assert_visual_v2_request_digests(value: &Obj<'_>, request: &Obj<'_>) -> PyResult<()> {
    for (k, msg) in [
        ("provider_idempotency_key", "V2 provider call"),
        ("command_digest", "full V2 command"),
        ("idempotency_key", "V2 paid command"),
    ] {
        check(
            value.get_item(k)?.eq(request.getattr(k)?)?,
            format!("{k} does not match {msg}"),
        )?;
    }
    Ok(())
}
#[pyfunction]
fn req2_from<'p>(class_obj: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    _assert_exact_visual_v2_request_fields(value)?;
    check(
        get(value, "contract_version")?.eq(V2)?,
        "V2 request downgrade or missing contract_version",
    )?;
    let rev = value.call_method1("get", ("requires_human_review", true))?;
    check(
        rev.is_instance_of::<PyBool>(),
        "requires_human_review must be a boolean",
    )?;
    let kw = PyDict::new(value.py());
    kw.set_item("plan", _parse_visual_v2_plan(&get(value, "plan")?)?)?;
    let nonce = get(value, "generation_nonce")?;
    kw.set_item(
        "generation_nonce",
        if nonce.is_truthy()? {
            nonce.str()?
        } else {
            PyString::new(value.py(), "")
        },
    )?;
    kw.set_item("requires_human_review", rev)?;
    kw.set_item("contract_version", value.get_item("contract_version")?)?;
    let request = class_obj.call((), Some(&kw))?;
    errors(&request, "invalid VisualMaterializationRequestV2")?;
    _assert_visual_v2_request_digests(value, &request)?;
    Ok(request)
}
#[pyfunction]
fn assert_visual_provider_key_reuse_safe_v2<'p>(
    existing: &Obj<'p>,
    incoming: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let class_obj = cls(existing.py(), REQ2)?;
    let validated = |v: &Obj<'p>| -> PyResult<Obj<'p>> {
        if !v.is_instance(&class_obj)? {
            return class_obj.call_method1("from_dict", (v,));
        }
        errors(v, "invalid VisualMaterializationRequestV2 object")?;
        Ok(v.clone())
    };
    let prior = validated(existing)?;
    let next = validated(incoming)?;
    let key = next.getattr("provider_idempotency_key")?;
    check(
        !prior.getattr("provider_idempotency_key")?.eq(&key)?
            || prior
                .getattr("command_digest")?
                .eq(next.getattr("command_digest")?)?,
        "provider_idempotency_key reuse with differing command_digest",
    )?;
    Ok(key)
}
#[pyfunction]
fn commit_errors<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyList>> {
    let e = PyList::empty(obj.py());
    let planned = obj.getattr("planned_refs")?;
    note(
        &e,
        !planned.eq(obj.getattr("downloaded_refs")?)? || !planned.eq(obj.getattr("sent_refs")?)?,
        "committed receipt requires exact reference lineage",
    )?;
    let sha = obj.getattr("artifact_sha256")?;
    note(
        &e,
        !sha.is_truthy()? || !digest(&sha)?,
        "committed receipt requires artifact_sha256",
    )?;
    note(
        &e,
        !obj.getattr("actual_width")?.is_truthy()? || !obj.getattr("actual_height")?.is_truthy()?,
        "committed receipt requires decoded dimensions",
    )?;
    note(
        &e,
        !get(&obj.getattr("semantic_validation")?, "ok")?.is(PyBool::new(obj.py(), true)),
        "committed receipt requires semantic_validation.ok=true",
    )?;
    let status = obj.getattr("human_review_status")?;
    note(
        &e,
        !status.eq("approved")? && !status.eq("not_required")?,
        "committed receipt requires human approval or explicit not_required",
    )?;
    Ok(e)
}
#[pyfunction]
fn receipt_valid<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyList>> {
    let e = PyList::empty(obj.py());
    note(
        &e,
        !digest(&obj.getattr("idempotency_key")?)? || !digest(&obj.getattr("plan_digest")?)?,
        "idempotency_key and plan_digest must be sha256 digests",
    )?;
    for k in ["provider", "model"] {
        note(
            &e,
            !obj.getattr(format!("requested_{k}"))?
                .eq(obj.getattr(format!("resolved_{k}"))?)?,
            format!("{k} fallback is forbidden"),
        )?;
    }
    let tr = obj.getattr("transport")?;
    note(
        &e,
        !cls(obj.py(), "ALLOWED_V1_TRANSPORTS")?.contains(&tr)?,
        format!("V1 transport must be one of ['piapi']; got {}", tr.repr()?),
    )?;
    if obj.getattr("status")?.eq("committed")? {
        e.call_method1("extend", (commit_errors(obj)?,))?;
    }
    note(
        &e,
        obj.getattr("degraded_reason")?.is_truthy()?,
        "degraded output is forbidden in V1",
    )?;
    Ok(e)
}
#[pyfunction]
fn receipt_from<'p>(class_obj: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = copydict(value)?;
    for k in ["planned_refs", "downloaded_refs", "sent_refs"] {
        d.set_item(
            k,
            tuple(&value.call_method1("get", (k, PyTuple::empty(value.py())))?)?,
        )?;
    }
    class_obj.call((), Some(&d))
}
fn dicts<'p>(seq: &Obj<'p>) -> PyResult<Obj<'p>> {
    let l = PyList::empty(seq.py());
    for v in seq.try_iter()? {
        l.append(v?.call_method0("to_dict")?)?;
    }
    Ok(l.into_any())
}
#[pyfunction]
fn cast_to_dict<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = PyDict::new(obj.py());
    d.set_item("beat_index", obj.getattr("beat_index")?)?;
    d.set_item("render_mode", obj.getattr("render_mode")?)?;
    d.set_item("roles", dicts(&obj.getattr("roles")?)?)?;
    Ok(d.into_any())
}
#[pyfunction]
fn planned_to_dict<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = PyDict::new(obj.py());
    d.set_item("role", obj.getattr("role")?)?;
    d.set_item("required", obj.getattr("required")?)?;
    d.set_item(
        "snapshot",
        obj.getattr("snapshot")?.call_method0("to_dict")?,
    )?;
    Ok(d.into_any())
}
#[pyfunction]
fn plan1_to_dict<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = PyDict::new(obj.py());
    d.set_item("run_id", obj.getattr("run_id")?)?;
    d.set_item("workspace_id", obj.getattr("workspace_id")?)?;
    d.set_item("beat_index", obj.getattr("beat_index")?)?;
    d.set_item("shot_list_digest", obj.getattr("shot_list_digest")?)?;
    d.set_item("render_mode", obj.getattr("render_mode")?)?;
    d.set_item("ordered_refs", dicts(&obj.getattr("ordered_refs")?)?)?;
    d.set_item("shot", obj.getattr("shot")?)?;
    d.set_item("prompt", obj.getattr("prompt")?)?;
    d.set_item(
        "prompt_constitution_version",
        obj.getattr("prompt_constitution_version")?,
    )?;
    d.set_item("plan_digest", obj.getattr("plan_digest")?)?;
    d.set_item("provider", obj.getattr("provider")?)?;
    d.set_item("model", obj.getattr("model")?)?;
    d.set_item("width", obj.getattr("width")?)?;
    d.set_item("height", obj.getattr("height")?)?;
    d.set_item("quality", obj.getattr("quality")?)?;
    d.set_item("lock_policy", obj.getattr("lock_policy")?)?;
    d.set_item("max_refs", obj.getattr("max_refs")?)?;
    Ok(d.into_any())
}
#[pyfunction]
fn plan2_to_dict<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = PyDict::new(obj.py());
    d.set_item("contract_version", obj.getattr("contract_version")?)?;
    d.set_item("run_id", obj.getattr("run_id")?)?;
    d.set_item("workspace_id", obj.getattr("workspace_id")?)?;
    d.set_item("beat_index", obj.getattr("beat_index")?)?;
    d.set_item("shot_list_digest", obj.getattr("shot_list_digest")?)?;
    d.set_item("visual_bridge_digest", obj.getattr("visual_bridge_digest")?)?;
    d.set_item("visual_policy", _deep_thaw(&obj.getattr("visual_policy")?)?)?;
    d.set_item("render_mode", obj.getattr("render_mode")?)?;
    d.set_item("ordered_refs", dicts(&obj.getattr("ordered_refs")?)?)?;
    d.set_item("shot", _deep_thaw(&obj.getattr("shot")?)?)?;
    d.set_item("prompt", obj.getattr("prompt")?)?;
    d.set_item(
        "prompt_constitution_version",
        obj.getattr("prompt_constitution_version")?,
    )?;
    d.set_item("plan_digest", obj.getattr("plan_digest")?)?;
    d.set_item("provider", obj.getattr("provider")?)?;
    d.set_item("model", obj.getattr("model")?)?;
    d.set_item("width", obj.getattr("width")?)?;
    d.set_item("height", obj.getattr("height")?)?;
    d.set_item("quality", obj.getattr("quality")?)?;
    d.set_item("lock_policy", obj.getattr("lock_policy")?)?;
    d.set_item("max_refs", obj.getattr("max_refs")?)?;
    Ok(d.into_any())
}
#[pyfunction]
fn req1_idempotency_key<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = PyDict::new(obj.py());
    d.set_item(
        "workspace_id",
        obj.getattr("plan")?.getattr("workspace_id")?,
    )?;
    d.set_item("run_id", obj.getattr("plan")?.getattr("run_id")?)?;
    d.set_item("beat_index", obj.getattr("plan")?.getattr("beat_index")?)?;
    d.set_item("plan_digest", obj.getattr("plan")?.getattr("plan_digest")?)?;
    d.set_item("generation_nonce", obj.getattr("generation_nonce")?)?;
    sha(d.as_any())
}
#[pyfunction]
fn req1_to_dict<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = PyDict::new(obj.py());
    d.set_item("contract_version", obj.getattr("contract_version")?)?;
    d.set_item("plan", obj.getattr("plan")?.call_method0("to_dict")?)?;
    d.set_item("generation_nonce", obj.getattr("generation_nonce")?)?;
    d.set_item(
        "requires_human_review",
        obj.getattr("requires_human_review")?,
    )?;
    d.set_item("idempotency_key", obj.getattr("idempotency_key")?)?;
    Ok(d.into_any())
}
#[pyfunction]
fn req2_idempotency_key<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    Ok(obj.getattr("command_digest")?)
}
#[pyfunction]
fn req2_provider_idempotency_key<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = PyDict::new(obj.py());
    d.set_item("purpose", "visual-provider-call.v2")?;
    d.set_item(
        "workspace_id",
        obj.getattr("plan")?.getattr("workspace_id")?,
    )?;
    d.set_item("run_id", obj.getattr("plan")?.getattr("run_id")?)?;
    d.set_item("beat_index", obj.getattr("plan")?.getattr("beat_index")?)?;
    d.set_item("plan_digest", obj.getattr("plan")?.getattr("plan_digest")?)?;
    d.set_item("generation_nonce", obj.getattr("generation_nonce")?)?;
    sha(d.as_any())
}
#[pyfunction]
fn req2_command_digest<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = PyDict::new(obj.py());
    d.set_item("contract_version", obj.getattr("contract_version")?)?;
    d.set_item(
        "workspace_id",
        obj.getattr("plan")?.getattr("workspace_id")?,
    )?;
    d.set_item("run_id", obj.getattr("plan")?.getattr("run_id")?)?;
    d.set_item("beat_index", obj.getattr("plan")?.getattr("beat_index")?)?;
    d.set_item(
        "plan_contract_version",
        obj.getattr("plan")?.getattr("contract_version")?,
    )?;
    d.set_item("plan_digest", obj.getattr("plan")?.getattr("plan_digest")?)?;
    d.set_item("generation_nonce", obj.getattr("generation_nonce")?)?;
    d.set_item(
        "requires_human_review",
        obj.getattr("requires_human_review")?,
    )?;
    d.set_item(
        "provider_idempotency_key",
        obj.getattr("provider_idempotency_key")?,
    )?;
    sha(d.as_any())
}
#[pyfunction]
fn req2_to_dict<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = PyDict::new(obj.py());
    d.set_item("contract_version", obj.getattr("contract_version")?)?;
    d.set_item("plan", obj.getattr("plan")?.call_method0("to_dict")?)?;
    d.set_item("generation_nonce", obj.getattr("generation_nonce")?)?;
    d.set_item(
        "requires_human_review",
        obj.getattr("requires_human_review")?,
    )?;
    d.set_item("command_digest", obj.getattr("command_digest")?)?;
    d.set_item(
        "provider_idempotency_key",
        obj.getattr("provider_idempotency_key")?,
    )?;
    d.set_item("idempotency_key", obj.getattr("idempotency_key")?)?;
    Ok(d.into_any())
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    m.add("Mapping", py.import("collections.abc")?.getattr("Mapping")?)?;
    m.add("deepcopy", py.import("copy")?.getattr("deepcopy")?)?;
    m.add("asdict", py.import("dataclasses")?.getattr("asdict")?)?;
    m.add("dataclass", py.import("dataclasses")?.getattr("dataclass")?)?;
    m.add("field", py.import("dataclasses")?.getattr("field")?)?;
    m.add("fields", py.import("dataclasses")?.getattr("fields")?)?;
    m.add("Any", py.import("typing")?.getattr("Any")?)?;
    m.add("Iterator", py.import("typing")?.getattr("Iterator")?)?;
    m.add("Literal", py.import("typing")?.getattr("Literal")?)?;
    m.add("Optional", py.import("typing")?.getattr("Optional")?)?;
    m.add(
        "is_digest",
        py.import("hiob_contracts.factory.digest")?
            .getattr("is_digest")?,
    )?;
    m.add(
        "sha256_digest",
        py.import("hiob_contracts.factory.digest")?
            .getattr("sha256_digest")?,
    )?;
    m.add("ReferenceOwner", literal(py, &["parzifal", "artemis"])?)?;
    m.add(
        "ReferenceKind",
        literal(py, &["character", "product", "evidence"])?,
    )?;
    m.add(
        "CastRole",
        literal(py, &["lead", "co_star", "product", "evidence"])?,
    )?;
    m.add(
        "RoleRequirement",
        literal(py, &["required", "optional", "forbidden"])?,
    )?;
    m.add(
        "ApprovalStatus",
        literal(py, &["approved", "draft", "revoked"])?,
    )?;
    m.add(
        "MaterializationStatus",
        literal(
            py,
            &["planned", "generating", "uploaded", "committed", "failed"],
        )?,
    )?;
    m.add("VISUAL_CONTRACT_VERSION_V1", "visual-materialization.v1")?;
    m.add("VISUAL_CONTRACT_VERSION_V2", "visual-materialization.v2")?;
    m.add("SEEDREAM_V1_MAX_REFS", 5)?;
    m.add("SEEDREAM_5_PRO_MODEL_ID", "seedream-5-pro")?;
    m.add("SEEDREAM_V1_TRANSPORT", "piapi")?;
    m.add("ALLOWED_V1_TRANSPORTS", PyFrozenSet::new(py, ["piapi"])?)?;
    m.add(
        "VISUAL_RENDER_MODES_V1",
        PyFrozenSet::new(
            py,
            [
                "persona_talk",
                "duet",
                "hands_demo",
                "product_solo",
                "social_proof",
                "scene_no_person",
                "situation_pov",
                "before_after",
            ],
        )?,
    )?;
    m.add(
        "_VISUAL_V2_REQUEST_FIELDS",
        PyFrozenSet::new(
            py,
            [
                "contract_version",
                "plan",
                "generation_nonce",
                "requires_human_review",
                "command_digest",
                "provider_idempotency_key",
                "idempotency_key",
            ],
        )?,
    )?;
    m.add("uuid", py.import("uuid")?)?;
    m.add_function(wrap_pyfunction!(_deep_freeze, m)?)?;
    m.add_function(wrap_pyfunction!(_deep_thaw, m)?)?;
    m.add_function(wrap_pyfunction!(_extra_forbid_dataclass_mapping, m)?)?;
    m.add_function(wrap_pyfunction!(_assert_exact_visual_v2_request_fields, m)?)?;
    m.add_function(wrap_pyfunction!(_parse_visual_v2_plan, m)?)?;
    m.add_function(wrap_pyfunction!(_assert_visual_v2_request_digests, m)?)?;
    m.add_function(wrap_pyfunction!(
        assert_visual_provider_key_reuse_safe_v2,
        m
    )?)?;
    m.add(
        "_plan_post_init",
        instance_method(
            m,
            PLAN2,
            "__post_init__",
            wrap_pyfunction!(post_init, m)?.into_any(),
        )?,
    )?;
    frozen_classes(m, include_str!("schema/visual_materialization.json"))?;
    let ns = PyDict::new(py);
    ns.set_item("__module__", m.name()?)?;
    ns.set_item(
        "__doc__",
        "Tuple-backed immutable JSON mapping safe for copy and pickle.",
    )?;
    ns.set_item("__slots__", PyTuple::new(py, ["_items"])?)?;
    let anns = PyDict::new(py);
    anns.set_item("_items", "tuple[tuple[str, Any], ...]")?;
    ns.set_item("__annotations__", anns)?;
    ns.set_item(
        "__init__",
        instance_method(
            m,
            "_FrozenJsonMapping",
            "__init__",
            wrap_pyfunction!(frozen_init, m)?.into_any(),
        )?,
    )?;
    ns.set_item(
        "__getitem__",
        instance_method(
            m,
            "_FrozenJsonMapping",
            "__getitem__",
            wrap_pyfunction!(frozen_get, m)?.into_any(),
        )?,
    )?;
    ns.set_item(
        "__iter__",
        instance_method(
            m,
            "_FrozenJsonMapping",
            "__iter__",
            wrap_pyfunction!(frozen_iter, m)?.into_any(),
        )?,
    )?;
    ns.set_item(
        "__len__",
        instance_method(
            m,
            "_FrozenJsonMapping",
            "__len__",
            wrap_pyfunction!(frozen_len, m)?.into_any(),
        )?,
    )?;
    ns.set_item(
        "__repr__",
        instance_method(
            m,
            "_FrozenJsonMapping",
            "__repr__",
            wrap_pyfunction!(frozen_repr, m)?.into_any(),
        )?,
    )?;
    ns.set_item(
        "__eq__",
        instance_method(
            m,
            "_FrozenJsonMapping",
            "__eq__",
            wrap_pyfunction!(frozen_eq, m)?.into_any(),
        )?,
    )?;
    ns.set_item(
        "__setattr__",
        instance_method(
            m,
            "_FrozenJsonMapping",
            "__setattr__",
            wrap_pyfunction!(frozen_set, m)?.into_any(),
        )?,
    )?;
    ns.set_item(
        "__deepcopy__",
        instance_method(
            m,
            "_FrozenJsonMapping",
            "__deepcopy__",
            wrap_pyfunction!(frozen_copy, m)?.into_any(),
        )?,
    )?;
    ns.set_item(
        "__reduce__",
        instance_method(
            m,
            "_FrozenJsonMapping",
            "__reduce__",
            wrap_pyfunction!(frozen_reduce, m)?.into_any(),
        )?,
    )?;
    m.add(
        "_FrozenJsonMapping",
        py.import("builtins")?.call_method1(
            "type",
            (
                "_FrozenJsonMapping",
                PyTuple::new(py, [m.getattr("Mapping")?])?,
                ns,
            ),
        )?,
    )?;
    for (c, n, f, d) in [
        (
            "ReferenceSnapshotV1",
            "validate",
            wrap_pyfunction!(ref_validate, m)?,
            "",
        ),
        (
            "ReferenceSnapshotV1",
            "to_dict",
            wrap_pyfunction!(as_dict, m)?,
            "",
        ),
        (
            "ReferenceSnapshotV1",
            "from_dict",
            wrap_pyfunction!(ref_from, m)?,
            "classmethod",
        ),
        (
            "CastRoleIntentV1",
            "to_dict",
            wrap_pyfunction!(as_dict, m)?,
            "",
        ),
        (
            "CastRoleIntentV1",
            "from_dict",
            wrap_pyfunction!(role_from, m)?,
            "classmethod",
        ),
        (
            "BeatCastIntentV1",
            "required_roles",
            wrap_pyfunction!(required_roles, m)?,
            "",
        ),
        (
            "BeatCastIntentV1",
            "forbidden_roles",
            wrap_pyfunction!(forbidden_roles, m)?,
            "",
        ),
        (
            "BeatCastIntentV1",
            "validate",
            wrap_pyfunction!(cast_validate, m)?,
            "",
        ),
        (
            "BeatCastIntentV1",
            "to_dict",
            wrap_pyfunction!(cast_to_dict, m)?,
            "",
        ),
        (
            "BeatCastIntentV1",
            "from_dict",
            wrap_pyfunction!(cast_from, m)?,
            "classmethod",
        ),
        (
            "PlannedReferenceV1",
            "to_dict",
            wrap_pyfunction!(planned_to_dict, m)?,
            "",
        ),
        (
            "PlannedReferenceV1",
            "from_dict",
            wrap_pyfunction!(planned_from, m)?,
            "classmethod",
        ),
        (
            "BeatFramePlanV1",
            "digest_payload",
            wrap_pyfunction!(plan_payload, m)?,
            "",
        ),
        (
            "BeatFramePlanV1",
            "_reference_errors",
            wrap_pyfunction!(ref_errors, m)?,
            "",
        ),
        (
            "BeatFramePlanV1",
            "validate",
            wrap_pyfunction!(plan1_valid, m)?,
            "",
        ),
        (
            "BeatFramePlanV1",
            "to_dict",
            wrap_pyfunction!(plan1_to_dict, m)?,
            "",
        ),
        (
            "BeatFramePlanV1",
            "create",
            wrap_pyfunction!(plan_create, m)?,
            "classmethod",
        ),
        (
            "BeatFramePlanV1",
            "from_dict",
            wrap_pyfunction!(plan1_from, m)?,
            "classmethod",
        ),
        (
            "BeatFramePlanV2",
            "__deepcopy__",
            wrap_pyfunction!(plan_copy, m)?,
            "",
        ),
        (
            "BeatFramePlanV2",
            "digest_payload",
            wrap_pyfunction!(plan_payload, m)?,
            "",
        ),
        (
            "BeatFramePlanV2",
            "validate",
            wrap_pyfunction!(plan2_valid, m)?,
            "",
        ),
        (
            "BeatFramePlanV2",
            "to_dict",
            wrap_pyfunction!(plan2_to_dict, m)?,
            "",
        ),
        (
            "BeatFramePlanV2",
            "create",
            wrap_pyfunction!(plan_create, m)?,
            "classmethod",
        ),
        (
            "BeatFramePlanV2",
            "from_v1",
            wrap_pyfunction!(upgrade, m)?,
            "classmethod",
        ),
        (
            "BeatFramePlanV2",
            "from_dict",
            wrap_pyfunction!(plan2_from, m)?,
            "classmethod",
        ),
        (
            "VisualMaterializationRequestV1",
            "validate",
            wrap_pyfunction!(req1_valid, m)?,
            "",
        ),
        (
            "VisualMaterializationRequestV1",
            "idempotency_key",
            wrap_pyfunction!(req1_idempotency_key, m)?,
            "property",
        ),
        (
            "VisualMaterializationRequestV1",
            "to_dict",
            wrap_pyfunction!(req1_to_dict, m)?,
            "",
        ),
        (
            "VisualMaterializationRequestV1",
            "from_dict",
            wrap_pyfunction!(req1_from, m)?,
            "classmethod",
        ),
        (
            "VisualMaterializationRequestV2",
            "validate",
            wrap_pyfunction!(req2_valid, m)?,
            "",
        ),
        (
            "VisualMaterializationRequestV2",
            "idempotency_key",
            wrap_pyfunction!(req2_idempotency_key, m)?,
            "property",
        ),
        (
            "VisualMaterializationRequestV2",
            "provider_idempotency_key",
            wrap_pyfunction!(req2_provider_idempotency_key, m)?,
            "property",
        ),
        (
            "VisualMaterializationRequestV2",
            "command_digest",
            wrap_pyfunction!(req2_command_digest, m)?,
            "property",
        ),
        (
            "VisualMaterializationRequestV2",
            "to_dict",
            wrap_pyfunction!(req2_to_dict, m)?,
            "",
        ),
        (
            "VisualMaterializationRequestV2",
            "from_dict",
            wrap_pyfunction!(req2_from, m)?,
            "classmethod",
        ),
        (
            "VisualMaterializationReceiptV1",
            "_committed_errors",
            wrap_pyfunction!(commit_errors, m)?,
            "",
        ),
        (
            "VisualMaterializationReceiptV1",
            "validate",
            wrap_pyfunction!(receipt_valid, m)?,
            "",
        ),
        (
            "VisualMaterializationReceiptV1",
            "to_dict",
            wrap_pyfunction!(as_dict, m)?,
            "",
        ),
        (
            "VisualMaterializationReceiptV1",
            "from_dict",
            wrap_pyfunction!(receipt_from, m)?,
            "classmethod",
        ),
    ] {
        let method = instance_method(m, c, n, f.into_any())?;
        let method = if d.is_empty() {
            method
        } else {
            py.import("builtins")?.call_method1(d, (method,))?
        };
        m.getattr(c)?.setattr(n, method)?;
    }
    m.setattr(
        "__all__",
        PyList::new(
            py,
            [
                "ALLOWED_V1_TRANSPORTS",
                "ApprovalStatus",
                "BeatCastIntentV1",
                "BeatFramePlanV1",
                "BeatFramePlanV2",
                "CastRole",
                "CastRoleIntentV1",
                "MaterializationStatus",
                "PlannedReferenceV1",
                "ReferenceKind",
                "ReferenceOwner",
                "ReferenceSnapshotV1",
                "RoleRequirement",
                "SEEDREAM_5_PRO_MODEL_ID",
                "SEEDREAM_V1_MAX_REFS",
                "SEEDREAM_V1_TRANSPORT",
                "VISUAL_CONTRACT_VERSION_V1",
                "VISUAL_CONTRACT_VERSION_V2",
                "VISUAL_RENDER_MODES_V1",
                "assert_visual_provider_key_reuse_safe_v2",
                "VisualMaterializationRequestV1",
                "VisualMaterializationRequestV2",
                "VisualMaterializationReceiptV1",
            ],
        )?,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visual_plans_preserve_identity_approval_and_provider_key_reuse() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(MOD)?;
            let fixtures = py.import("json")?.call_method1(
                "loads",
                (include_str!("../tests/native/visual-materialization.json"),),
            )?;
            let plan = m
                .getattr(PLAN1)?
                .call_method1("from_dict", (fixtures.get_item("plan")?,))?;
            assert!(plan.call_method0("validate")?.is_empty()?);
            let data = fixtures.get_item("request")?;
            let request = m.getattr(REQ2)?.call_method1("from_dict", (&data,))?;
            assert!(request.call_method0("to_dict")?.eq(&data)?);
            let plan = request.getattr("plan")?;
            let review = plan.getattr("visual_policy")?;
            assert!(review.set_item("allow_all_persona", true).is_err());
            assert!(py
                .import("copy")?
                .call_method1("deepcopy", (&plan,))?
                .eq(&plan)?);
            assert!(py
                .import("pickle")?
                .call_method1(
                    "loads",
                    (py.import("pickle")?.call_method1("dumps", (&plan,))?,)
                )?
                .eq(&plan)?);
            let changes = PyDict::new(py);
            changes.set_item(
                "requires_human_review",
                !request.getattr("requires_human_review")?.is_truthy()?,
            )?;
            let changed =
                py.import("dataclasses")?
                    .call_method("replace", (&request,), Some(&changes))?;
            assert!(request
                .getattr("provider_idempotency_key")?
                .eq(changed.getattr("provider_idempotency_key")?)?);
            assert!(assert_visual_provider_key_reuse_safe_v2(&request, &changed).is_err());
            for key in [
                "command_digest",
                "provider_idempotency_key",
                "idempotency_key",
                "contract_version",
            ] {
                let wrong = copydict(&data)?;
                wrong.set_item(key, "different")?;
                assert!(m
                    .getattr(REQ2)?
                    .call_method1("from_dict", (wrong,))
                    .is_err());
            }
            let receipt = m
                .getattr("VisualMaterializationReceiptV1")?
                .call_method1("from_dict", (fixtures.get_item("receipt")?,))?;
            assert!(receipt.call_method0("validate")?.is_empty()?);
            Ok(())
        })
        .unwrap()
    }

    #[test]
    fn rejects_invalid_provider_inputs_with_the_historical_errors() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(MOD)?;
            let json = py.import("json")?;
            let fixtures = json.call_method1(
                "loads",
                (include_str!("../tests/native/visual-materialization.json"),),
            )?;
            let cases = json.call_method1(
                "loads",
                (include_str!("../tests/native/visual-invalid.json"),),
            )?;
            for case in cases.try_iter()? {
                let case = case?.cast_into::<PyDict>()?;
                let fixture = case.as_any().get_item("fixture")?.extract::<String>()?;
                let class = match fixture.as_str() {
                    "plan" => PLAN1,
                    "request" => REQ2,
                    "receipt" => "VisualMaterializationReceiptV1",
                    _ => panic!("unknown fixture {fixture}"),
                };
                let input = py
                    .import("copy")?
                    .call_method1("deepcopy", (fixtures.get_item(&fixture)?,))?;
                let mut parent = input.clone();
                let path = case.as_any().get_item("path")?.cast_into::<PyList>()?;
                for i in 0..path.len() - 1 {
                    parent = parent.get_item(path.get_item(i)?)?;
                }
                parent.set_item(
                    path.get_item(path.len() - 1)?,
                    case.as_any().get_item("value")?,
                )?;
                let result = m
                    .getattr(class)?
                    .call_method1("from_dict", (input,))
                    .and_then(|v| v.call_method0("validate"));
                if let Some(kind) = case.get_item("error_type")? {
                    let exc = result.unwrap_err();
                    assert!(
                        exc.get_type(py).name()?.as_any().eq(&kind)?,
                        "{fixture} {path}"
                    );
                    assert!(
                        exc.value(py)
                            .str()?
                            .as_any()
                            .eq(case.as_any().get_item("error")?)?,
                        "{fixture} {path}"
                    );
                } else {
                    assert!(
                        result?.eq(case.as_any().get_item("errors")?)?,
                        "{fixture} {path}"
                    );
                }
            }
            Ok(())
        })
        .unwrap()
    }
}
