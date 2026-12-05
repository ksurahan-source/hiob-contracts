use crate::classes::{frozen_classes, instance_method};
use pyo3::{
    exceptions::{PyTypeError, PyValueError},
    prelude::*,
    types::{PyBool, PyDict, PyFloat, PyInt, PyList, PyString, PyTuple},
};
type Obj<'p> = Bound<'p, PyAny>;
const MODULE: &str = "hiob_contracts.element_locks";
fn none(py: Python<'_>) -> Obj<'_> {
    py.None().into_bound(py)
}
fn get<'p>(v: &Obj<'p>, k: &str) -> PyResult<Obj<'p>> {
    v.call_method1("get", (k,))
}
fn read<'p>(v: &Obj<'p>, k: &str) -> PyResult<String> {
    _s(&get(v, k)?)
}
fn blank_dict<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    if v.is_truthy()? {
        Ok(v.clone())
    } else {
        Ok(PyDict::new(v.py()).into_any())
    }
}
fn copy_dict<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    v.py().get_type::<PyDict>().call1((blank_dict(v)?,))
}
fn none_if_empty<'p>(v: &Obj<'p>, k: &str) -> PyResult<Obj<'p>> {
    let s = read(v, k)?;
    Ok(if s.is_empty() {
        none(v.py())
    } else {
        PyString::new(v.py(), &s).into_any()
    })
}
fn truth(v: &Obj<'_>) -> PyResult<bool> {
    v.is_truthy()
}
#[pyfunction]
fn _s(v: &Obj<'_>) -> PyResult<String> {
    if truth(v)? {
        v.str()?.call_method0("strip")?.extract()
    } else {
        Ok(String::new())
    }
}
fn safe_int<'p>(v: &Obj<'p>, default: Obj<'p>) -> PyResult<Obj<'p>> {
    if v.is_none() || v.is_instance_of::<PyBool>() {
        return Ok(default);
    }
    if v.is_instance_of::<PyInt>() {
        return Ok(v.clone());
    }
    let py = v.py();
    let convert = || -> PyResult<Obj<'p>> {
        let s = if v.is_instance_of::<PyFloat>() {
            v.clone()
        } else {
            v.str()?.call_method0("strip")?
        };
        let f = py.get_type::<PyFloat>().call1((s,))?;
        py.get_type::<PyInt>().call1((f,))
    };
    match convert() {
        Err(e) if e.is_instance_of::<PyValueError>(py) || e.is_instance_of::<PyTypeError>(py) => {
            Ok(default)
        }
        r => r,
    }
}
fn zero() -> Py<PyAny> {
    Python::attach(|py| 0i32.into_pyobject(py).unwrap().into_any().unbind())
}
#[pyfunction(signature=(v,default=zero()),text_signature="(v, default=0)")]
fn _safe_int<'p>(v: &Obj<'p>, default: Py<PyAny>) -> PyResult<Obj<'p>> {
    safe_int(v, default.into_bound(v.py()))
}
#[pyfunction]
fn has_image(obj: &Obj<'_>) -> PyResult<bool> {
    Ok(obj.getattr("storage_key")?.is_truthy()? || obj.getattr("url")?.is_truthy()?)
}
#[pyfunction]
fn ref_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let kind = obj.getattr("kind")?;
    Ok(
        if obj
            .py()
            .import(MODULE)?
            .getattr("ELEMENT_KINDS")?
            .contains(&kind)?
        {
            vec![]
        } else {
            vec![format!("ElementRef.kind 미지원: {kind}")]
        },
    )
}
#[pyfunction]
fn ref_dict<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.py()
        .import("dataclasses")?
        .call_method1("asdict", (obj,))
}
#[pyfunction]
fn hero_validate<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let h = obj.getattr("hero_cut")?;
    if h.is_none() {
        Ok(PyList::empty(obj.py()).into_any())
    } else {
        h.call_method0("validate")
    }
}
#[pyfunction]
fn character_validate<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyList>> {
    let py = obj.py();
    let errs = PyList::empty(py);
    if !obj.getattr("persona_id")?.is_truthy()? {
        errs.append("CharacterLock.persona_id 없음")?;
    }
    errs.call_method1("extend", (hero_validate(obj)?,))?;
    let kw = PyDict::new(py);
    kw.set_item("subject_id", obj.getattr("persona_id")?)?;
    for f in ["face_id", "voice_id", "identity_binding_digest"] {
        kw.set_item(f, obj.getattr(f)?)?;
    }
    errs.call_method1(
        "extend",
        (py.import(MODULE)?
            .call_method("character_identity_binding_errors_v1", (), Some(&kw))?,),
    )?;
    Ok(errs)
}
fn filtered(v: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut out = Vec::new();
    for item in v.try_iter()? {
        let s = _s(&item?)?;
        if !s.is_empty() {
            out.push(s);
        }
    }
    Ok(out)
}
#[pyfunction]
fn _character_constraint_parts(character: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut out = Vec::new();
    if character.is_none() {
        return Ok(out);
    }
    let wardrobe = character.getattr("wardrobe")?;
    let raw = get(&wardrobe, "forbidden")?;
    let forbidden = if raw.is_truthy()? {
        filtered(&raw)?
    } else {
        vec![]
    };
    let outfit = read(&wardrobe, "outfit")?;
    if !outfit.is_empty() {
        out.push(format!("복색 락: {outfit} 착장을 유지."));
    }
    if !forbidden.is_empty() {
        out.push(format!("금지 착장: {}.", forbidden.join(", ")));
    }
    Ok(out)
}
#[pyfunction]
fn _has_hero_cut(lock: &Obj<'_>) -> PyResult<bool> {
    if !lock.is_truthy()? {
        return Ok(false);
    }
    let h = lock.getattr("hero_cut")?;
    Ok(h.is_truthy()? && h.call_method0("has_image")?.is_truthy()?)
}
#[pyfunction]
fn _product_constraint_parts(product: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut out = Vec::new();
    if product.is_none() {
        return Ok(out);
    }
    let constraints = filtered(&product.getattr("constraints")?)?;
    if _has_hero_cut(product)? {
        out.push("제품 락: 참조 제품 이미지의 실물을 그대로 유지 — 형태·라벨·색을 발명하거나 변형하지 말 것.".into());
    }
    if !constraints.is_empty() {
        out.push(format!("제품 제약: {}.", constraints.join("; ")));
    }
    Ok(out)
}
#[pyfunction]
fn _background_constraint_parts(background: &Obj<'_>) -> PyResult<Vec<String>> {
    if background.is_none() {
        return Ok(vec![]);
    }
    if _has_hero_cut(background)? {
        return Ok(vec![
            "배경 락: 참조 배경 이미지의 장소·조명·톤과 일치시킬 것(경쟁사·타 브랜드 요소 금지)."
                .into(),
        ]);
    }
    let text = _s(&background.getattr("text_lock")?)?;
    Ok(if text.is_empty() {
        vec![]
    } else {
        vec![format!("배경 락: {text}")]
    })
}
#[pyfunction]
fn _ref_from<'p>(d: &Obj<'p>, kind: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = d.py();
    if !d.is_truthy()? {
        return Ok(none(py));
    }
    let t = py.import(MODULE)?.getattr("ElementRef")?;
    if d.is_instance(&t)? {
        return Ok(d.clone());
    }
    if !d.is_instance_of::<PyDict>() {
        return Ok(none(py));
    }
    let kw = PyDict::new(py);
    kw.set_item("kind", kind)?;
    for f in ["storage_key", "url", "artifact_id", "derived_from"] {
        kw.set_item(f, none_if_empty(d, f)?)?;
    }
    t.call((), Some(&kw))
}
fn hero<'p>(row: &Obj<'p>, kind: &str) -> PyResult<Obj<'p>> {
    _ref_from(
        &get(row, "hero_cut")?,
        PyString::new(row.py(), kind).as_any(),
    )
}
#[pyfunction]
fn _character_locks_from_dict<'p>(value: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    let py = value.py();
    let out = PyDict::new(py);
    let t = py.import(MODULE)?.getattr("CharacterLock")?;
    for row in blank_dict(&get(value, "characters")?)?
        .call_method0("items")?
        .try_iter()?
    {
        let row = row?;
        let id = row.get_item(0)?;
        let raw = blank_dict(&row.get_item(1)?)?;
        let sheet = blank_dict(&get(&raw, "sheet")?)?;
        let kw = PyDict::new(py);
        kw.set_item("persona_id", _s(&id)?)?;
        kw.set_item("hero_cut", hero(&raw, "character")?)?;
        for f in [
            "voice_persona",
            "face_id",
            "voice_id",
            "identity_binding_digest",
        ] {
            kw.set_item(f, none_if_empty(&raw, f)?)?;
        }
        kw.set_item("sheet", copy_dict(&sheet)?)?;
        let wardrobe = get(&sheet, "wardrobe")?;
        let wardrobe = if wardrobe.is_truthy()? {
            wardrobe
        } else {
            get(&raw, "wardrobe")?
        };
        kw.set_item("wardrobe", copy_dict(&wardrobe)?)?;
        out.set_item(id, t.call((), Some(&kw))?)?;
    }
    Ok(out)
}
#[pyfunction]
fn _product_lock_from_dict<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    let product = get(value, "product")?;
    if !product.is_truthy()? {
        return Ok(none(py));
    }
    let sheet = blank_dict(&get(&product, "sheet")?)?;
    let constraints = get(&sheet, "constraints")?;
    let constraints = if constraints.is_truthy()? {
        constraints
    } else {
        get(&product, "constraints")?
    };
    let mut keep = Vec::new();
    if constraints.is_truthy()? {
        for item in constraints.try_iter()? {
            let item = item?;
            if !_s(&item)?.is_empty() {
                keep.push(item);
            }
        }
    }
    let kw = PyDict::new(py);
    kw.set_item("hero_cut", hero(&product, "product")?)?;
    kw.set_item("sheet", copy_dict(&sheet)?)?;
    kw.set_item("constraints", PyTuple::new(py, keep)?)?;
    py.import(MODULE)?
        .getattr("ProductLock")?
        .call((), Some(&kw))
}
#[pyfunction]
fn _background_lock_from_dict<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    let b = get(value, "background")?;
    if !b.is_truthy()? {
        return Ok(none(py));
    }
    let kw = PyDict::new(py);
    kw.set_item("hero_cut", hero(&b, "background")?)?;
    kw.set_item("text_lock", read(&b, "text_lock")?)?;
    kw.set_item("sheet", copy_dict(&get(&b, "sheet")?)?)?;
    py.import(MODULE)?
        .getattr("BackgroundLock")?
        .call((), Some(&kw))
}
#[pyfunction]
fn is_approved(obj: &Obj<'_>) -> PyResult<bool> {
    obj.getattr("status")?.eq("approved")
}
fn empty_string() -> Py<PyAny> {
    Python::attach(|py| PyString::new(py, "").into_any().unbind())
}
#[pyfunction(signature=(obj,by=empty_string()),text_signature="(obj, by='')")]
fn approve<'p>(obj: &Obj<'p>, by: Py<PyAny>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let v = obj.getattr("version")?.add(1)?;
    let e = PyDict::new(py);
    e.set_item("version", &v)?;
    e.set_item("action", "approve")?;
    e.set_item("by", by)?;
    let kw = PyDict::new(py);
    kw.set_item("status", "approved")?;
    kw.set_item("version", v)?;
    let history = py
        .get_type::<PyList>()
        .call1((obj.getattr("version_history")?,))?;
    history.call_method1("append", (e,))?;
    kw.set_item(
        "version_history",
        py.get_type::<PyTuple>().call1((history,))?,
    )?;
    py.import("dataclasses")?
        .call_method("replace", (obj,), Some(&kw))
}
#[pyfunction]
fn matches_scope(obj: &Obj<'_>, workspace_id: &Obj<'_>, brand_slug: &Obj<'_>) -> PyResult<bool> {
    let ws = _s(workspace_id)?;
    let brand = _s(brand_slug)?;
    let own_ws = _s(&obj.getattr("workspace_id")?)?;
    let own_brand = _s(&obj.getattr("brand_slug")?)?;
    Ok(!ws.is_empty() && !brand.is_empty() && ws == own_ws && brand == own_brand)
}
#[pyfunction]
fn for_scope<'p>(obj: &Obj<'p>, workspace_id: &Obj<'p>, brand_slug: &Obj<'p>) -> PyResult<Obj<'p>> {
    if obj
        .call_method1("matches_scope", (workspace_id, brand_slug))?
        .is_truthy()?
    {
        Ok(obj.clone())
    } else {
        Ok(none(obj.py()))
    }
}
#[pyfunction]
fn character<'p>(obj: &Obj<'p>, persona_id: &Obj<'p>) -> PyResult<Obj<'p>> {
    if !persona_id.is_truthy()? {
        return Ok(none(obj.py()));
    }
    obj.getattr("characters")?
        .call_method1("get", (persona_id,))
}
fn permitted(obj: &Obj<'_>, workspace_id: &Obj<'_>, brand_slug: &Obj<'_>) -> PyResult<bool> {
    Ok(obj.getattr("is_approved")?.is_truthy()?
        && (!(workspace_id.is_truthy()? || brand_slug.is_truthy()?)
            || obj
                .call_method1("matches_scope", (workspace_id, brand_slug))?
                .is_truthy()?))
}
#[pyfunction(signature=(obj,persona_id=empty_string(),*,workspace_id=empty_string(),brand_slug=empty_string()),text_signature="(obj, persona_id='', *, workspace_id='', brand_slug='')")]
fn approved_refs<'p>(
    obj: &Obj<'p>,
    persona_id: Py<PyAny>,
    workspace_id: Py<PyAny>,
    brand_slug: Py<PyAny>,
) -> PyResult<Bound<'p, PyList>> {
    let py = obj.py();
    let out = PyList::empty(py);
    if permitted(obj, workspace_id.bind(py), brand_slug.bind(py))? {
        for v in [
            obj.call_method1("character", (persona_id,))?,
            obj.getattr("product")?,
            obj.getattr("background")?,
        ] {
            if _has_hero_cut(&v)? {
                out.append(v.getattr("hero_cut")?)?;
            }
        }
    }
    Ok(out)
}
#[pyfunction(signature=(obj,persona_id=empty_string(),*,workspace_id=empty_string(),brand_slug=empty_string()),text_signature="(obj, persona_id='', *, workspace_id='', brand_slug='')")]
fn constraint_prompt(
    obj: &Obj<'_>,
    persona_id: Py<PyAny>,
    workspace_id: Py<PyAny>,
    brand_slug: Py<PyAny>,
) -> PyResult<String> {
    let py = obj.py();
    if !permitted(obj, workspace_id.bind(py), brand_slug.bind(py))? {
        return Ok(String::new());
    }
    let mut parts = _character_constraint_parts(&obj.call_method1("character", (persona_id,))?)?;
    parts.extend(_product_constraint_parts(&obj.getattr("product")?)?);
    parts.extend(_background_constraint_parts(&obj.getattr("background")?)?);
    Ok(if parts.is_empty() {
        String::new()
    } else {
        format!(" {}", parts.join(" "))
    })
}
#[pyfunction]
fn locks_validate<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyList>> {
    let py = obj.py();
    let module = py.import(MODULE)?;
    let errs = PyList::empty(py);
    let status = obj.getattr("status")?;
    let version = obj.getattr("version")?;
    if !module.getattr("LOCK_STATUSES")?.contains(&status)? {
        errs.append(format!("status 미지원: {status}"))?;
    }
    if !version.is_instance_of::<PyInt>() || version.lt(0)? {
        errs.append(format!("version 정수(>=0) 아님: {}", version.repr()?))?;
    }
    let cls = module.getattr("CharacterLock")?;
    let chars = blank_dict(&obj.getattr("characters")?)?;
    let mut hero_found = false;
    for c in chars.call_method0("values")?.try_iter()? {
        let c = c?;
        if c.is_instance(&cls)? {
            errs.call_method1("extend", (c.call_method0("validate")?,))?;
            if !hero_found {
                hero_found = _has_hero_cut(&c)?;
            }
        }
    }
    let product = obj.getattr("product")?;
    let bg = obj.getattr("background")?;
    for lock in [&product, &bg] {
        if !lock.is_none() {
            errs.call_method1("extend", (lock.call_method0("validate")?,))?;
        }
    }
    if obj.getattr("is_approved")?.is_truthy()?
        && !(hero_found || _has_hero_cut(&product)? || _has_hero_cut(&bg)?)
    {
        errs.append("approved인데 히어로컷 이미지 0 (락 소스 부재)")?;
    }
    Ok(errs)
}
#[pyfunction]
fn locks_from<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let raw = blank_dict(d)?;
    let kw = PyDict::new(py);
    kw.set_item(
        "version",
        safe_int(&get(&raw, "version")?, 0u8.into_pyobject(py)?.into_any())?,
    )?;
    let status = read(&raw, "status")?;
    kw.set_item("status", if status.is_empty() { "draft" } else { &status })?;
    for f in ["authored_by", "workspace_id", "brand_slug"] {
        kw.set_item(f, read(&raw, f)?)?;
    }
    kw.set_item("characters", _character_locks_from_dict(&raw)?)?;
    kw.set_item("product", _product_lock_from_dict(&raw)?)?;
    kw.set_item("background", _background_lock_from_dict(&raw)?)?;
    let history = get(&raw, "version_history")?;
    kw.set_item(
        "version_history",
        if history.is_truthy()? {
            py.get_type::<PyTuple>().call1((history,))?
        } else {
            PyTuple::empty(py).into_any()
        },
    )?;
    cls.call((), Some(&kw))
}
fn properties<'p>(obj: &Obj<'p>, fields: &[&str]) -> PyResult<Bound<'p, PyDict>> {
    let d = PyDict::new(obj.py());
    for &f in fields {
        let val = obj.getattr(f)?;
        let val = match f {
            "hero_cut" => {
                if val.is_truthy()? {
                    val.call_method0("to_dict")?
                } else {
                    none(obj.py())
                }
            }
            "constraints" | "version_history" => obj.py().get_type::<PyList>().call1((val,))?,
            _ => val,
        };
        d.set_item(f, val)?;
    }
    Ok(d)
}
#[pyfunction]
fn locks_dict<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    let py = obj.py();
    let d = properties(
        obj,
        &[
            "version",
            "status",
            "authored_by",
            "workspace_id",
            "brand_slug",
        ],
    )?;
    let chars = PyDict::new(py);
    let t = py.import(MODULE)?.getattr("CharacterLock")?;
    for pair in obj
        .getattr("characters")?
        .call_method0("items")?
        .try_iter()?
    {
        let pair = pair?;
        let c = pair.get_item(1)?;
        if c.is_instance(&t)? {
            chars.set_item(
                pair.get_item(0)?,
                properties(
                    &c,
                    &[
                        "hero_cut",
                        "voice_persona",
                        "face_id",
                        "voice_id",
                        "identity_binding_digest",
                        "sheet",
                        "wardrobe",
                    ],
                )?,
            )?;
        }
    }
    d.set_item("characters", chars)?;
    for (f, fields) in [
        ("product", &["hero_cut", "sheet", "constraints"][..]),
        ("background", &["hero_cut", "text_lock", "sheet"][..]),
    ] {
        let item = obj.getattr(f)?;
        d.set_item(
            f,
            if item.is_none() {
                item
            } else {
                properties(&item, fields)?.into_any()
            },
        )?;
    }
    d.set_item(
        "version_history",
        py.get_type::<PyList>()
            .call1((obj.getattr("version_history")?,))?,
    )?;
    Ok(d)
}
#[pyfunction(signature=(records,*,workspace_id,brand_slug))]
fn standing_lookup<'p>(
    records: &Obj<'p>,
    workspace_id: &Obj<'p>,
    brand_slug: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let py = records.py();
    let ws = _s(workspace_id)?;
    let brand = _s(brand_slug)?;
    if ws.is_empty() || brand.is_empty() {
        return Ok(none(py));
    }
    let typ = py.import(MODULE)?.getattr("ElementLocks")?;
    for row in records.try_iter()? {
        let row = row?;
        if row.is_none() {
            continue;
        }
        let lock = if row.is_instance(&typ)? {
            row
        } else {
            typ.call_method1(
                "from_dict",
                (if row.is_instance_of::<PyDict>() {
                    row
                } else {
                    none(py)
                },),
            )?
        };
        if lock
            .call_method1("matches_scope", (&ws, &brand))?
            .is_truthy()?
        {
            return Ok(lock);
        }
    }
    Ok(none(py))
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    for (path, names) in [
        ("typing", &["Any", "Iterable", "Optional", "Union"][..]),
        ("dataclasses", &["dataclass", "field", "asdict"][..]),
        (
            "hiob_contracts.character_identity_v1",
            &["character_identity_binding_errors_v1"][..],
        ),
    ] {
        let src = py.import(path)?;
        for &n in names {
            m.add(n, src.getattr(n)?)?;
        }
    }
    m.add("LOCK_STATUSES", PyTuple::new(py, ["draft", "approved"])?)?;
    m.add(
        "ELEMENT_KINDS",
        PyTuple::new(py, ["character", "product", "background"])?,
    )?;
    frozen_classes(m, include_str!("schema/element_locks.json"))?;
    m.add_function(wrap_pyfunction!(_s, m)?)?;
    m.add_function(wrap_pyfunction!(_safe_int, m)?)?;
    m.add_function(wrap_pyfunction!(_character_constraint_parts, m)?)?;
    m.add_function(wrap_pyfunction!(_product_constraint_parts, m)?)?;
    m.add_function(wrap_pyfunction!(_background_constraint_parts, m)?)?;
    m.add_function(wrap_pyfunction!(_has_hero_cut, m)?)?;
    m.add_function(wrap_pyfunction!(_character_locks_from_dict, m)?)?;
    m.add_function(wrap_pyfunction!(_product_lock_from_dict, m)?)?;
    m.add_function(wrap_pyfunction!(_background_lock_from_dict, m)?)?;
    m.add_function(wrap_pyfunction!(standing_lookup, m)?)?;
    m.add_function(wrap_pyfunction!(_ref_from, m)?)?;
    for (class, name, func, decorator) in [
        (
            "ElementRef",
            "has_image",
            wrap_pyfunction!(has_image, m)?,
            None,
        ),
        (
            "ElementRef",
            "validate",
            wrap_pyfunction!(ref_validate, m)?,
            None,
        ),
        (
            "ElementRef",
            "to_dict",
            wrap_pyfunction!(ref_dict, m)?,
            None,
        ),
        (
            "CharacterLock",
            "validate",
            wrap_pyfunction!(character_validate, m)?,
            None,
        ),
        (
            "ProductLock",
            "validate",
            wrap_pyfunction!(hero_validate, m)?,
            None,
        ),
        (
            "BackgroundLock",
            "validate",
            wrap_pyfunction!(hero_validate, m)?,
            None,
        ),
        (
            "ElementLocks",
            "is_approved",
            wrap_pyfunction!(is_approved, m)?,
            Some("property"),
        ),
        (
            "ElementLocks",
            "approve",
            wrap_pyfunction!(approve, m)?,
            None,
        ),
        (
            "ElementLocks",
            "matches_scope",
            wrap_pyfunction!(matches_scope, m)?,
            None,
        ),
        (
            "ElementLocks",
            "for_scope",
            wrap_pyfunction!(for_scope, m)?,
            None,
        ),
        (
            "ElementLocks",
            "character",
            wrap_pyfunction!(character, m)?,
            None,
        ),
        (
            "ElementLocks",
            "approved_refs",
            wrap_pyfunction!(approved_refs, m)?,
            None,
        ),
        (
            "ElementLocks",
            "constraint_prompt",
            wrap_pyfunction!(constraint_prompt, m)?,
            None,
        ),
        (
            "ElementLocks",
            "validate",
            wrap_pyfunction!(locks_validate, m)?,
            None,
        ),
        (
            "ElementLocks",
            "from_dict",
            wrap_pyfunction!(locks_from, m)?,
            Some("classmethod"),
        ),
        (
            "ElementLocks",
            "to_dict",
            wrap_pyfunction!(locks_dict, m)?,
            None,
        ),
    ] {
        let method = instance_method(m, class, name, func.into_any())?;
        let method = if let Some(name) = decorator {
            py.import("builtins")?.call_method1(name, (method,))?
        } else {
            method
        };
        m.getattr(class)?.setattr(name, method)?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn approved_element_sources_bind_workspace_brand_and_exact_persona() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(MODULE)?;
            let cls = m.getattr("ElementLocks")?;
            let json = py.import("json")?;
            let cases = json.call_method1(
                "loads",
                (include_str!("../tests/native/element-locks.json"),),
            )?;
            for row in cases.try_iter()? {
                let row = row?;
                let raw = row.get_item("input")?;
                let lock = cls.call_method1("from_dict", (&raw,))?;
                assert!(lock.call_method0("to_dict")?.eq(row.get_item("value")?)?);
                assert!(lock.call_method0("validate")?.eq(row.get_item("errors")?)?);
                assert!(cls
                    .call_method1("from_dict", (lock.call_method0("to_dict")?,))?
                    .eq(&lock)?);
                let by = PyDict::new(py);
                by.set_item("by", "founder")?;
                let approved = lock.call_method("approve", (), Some(&by))?;
                assert!(approved
                    .getattr("version")?
                    .eq(lock.getattr("version")?.add(1)?)?);
                assert!(approved
                    .getattr("version_history")?
                    .get_item(-1)?
                    .get_item("by")?
                    .eq("founder")?);
                for expected in row.get_item("calls")?.try_iter()? {
                    let expected = expected?;
                    let ws = expected.get_item("ws")?;
                    let b = expected.get_item("brand")?;
                    let person = expected.get_item("person")?;
                    let scope = PyDict::new(py);
                    scope.set_item("workspace_id", &ws)?;
                    scope.set_item("brand_slug", &b)?;
                    let matched = expected.get_item("matches")?.is_truthy()?;
                    assert_eq!(
                        lock.call_method1("for_scope", (&ws, &b))?.is(&lock),
                        matched
                    );
                    assert_eq!(
                        !m.call_method(
                            "standing_lookup",
                            (PyList::new(py, [py.None().into_bound(py), raw.clone()])?,),
                            Some(&scope)
                        )?
                        .is_none(),
                        matched
                    );
                    let refs = lock.call_method("approved_refs", (&person,), Some(&scope))?;
                    let got = PyList::empty(py);
                    for r in refs.try_iter()? {
                        got.append(r?.call_method0("to_dict")?)?;
                    }
                    assert!(got.eq(expected.get_item("refs")?)?);
                    assert!(lock
                        .call_method("constraint_prompt", (person,), Some(&scope))?
                        .eq(expected.get_item("prompt")?)?);
                }
            }
            for input in ["2.5", "3", "x"] {
                assert!(m.call_method1("_safe_int", (input, 17))?.eq(match input {
                    "2.5" => 2,
                    "3" => 3,
                    _ => 17,
                })?);
            }
            assert!(m.call_method1("_safe_int", (false, 17))?.eq(17)?);
            let invalid = m.getattr("ElementRef")?.call1(("invalid",))?;
            assert!(invalid.call_method0("validate")?.len()? > 0);
            let empty = m.getattr("CharacterLock")?.call1(("",))?;
            assert!(empty.call_method0("validate")?.len()? > 0);
            Ok(())
        })
        .unwrap()
    }
}
