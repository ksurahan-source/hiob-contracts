use crate::classes::{frozen_classes, instance_method};
use pyo3::{
    prelude::*,
    types::{PyDict, PyList, PyString, PyTuple},
};
type Obj<'p> = Bound<'p, PyAny>;
const MODULE: &str = "hiob_contracts.parzifal_master_sheet";
fn none(py: Python<'_>) -> Obj<'_> {
    py.None().into_bound(py)
}
fn get<'p>(d: &Obj<'p>, key: &str) -> PyResult<Obj<'p>> {
    d.call_method1("get", (key,))
}
fn or_dict<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    Ok(if v.is_truthy()? {
        v.clone()
    } else {
        PyDict::new(v.py()).into_any()
    })
}
fn dict_copy<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    v.py().get_type::<PyDict>().call1((or_dict(v)?,))
}
fn text<'p>(v: &Obj<'p>, fallback: &str) -> PyResult<Obj<'p>> {
    Ok(if v.is_truthy()? {
        v.str()?.into_any()
    } else {
        PyString::new(v.py(), fallback).into_any()
    })
}
fn copy_attrs<'p>(obj: &Obj<'p>, fields: &[&str]) -> PyResult<Bound<'p, PyDict>> {
    let d = PyDict::new(obj.py());
    for &f in fields {
        d.set_item(f, obj.getattr(f)?)?;
    }
    Ok(d)
}
fn typ<'p>(py: Python<'p>, name: &str) -> PyResult<Obj<'p>> {
    py.import(MODULE)?.getattr(name)
}
fn build<'p>(py: Python<'p>, name: &str, kw: &Bound<'p, PyDict>) -> PyResult<Obj<'p>> {
    typ(py, name)?.call((), Some(kw))
}
fn panel_base<'p>(panel: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    copy_attrs(
        panel,
        &[
            "slot",
            "label",
            "storage_key",
            "url",
            "engine",
            "derived_from",
        ],
    )
}
#[pyfunction]
fn panel_has_image(obj: &Obj<'_>) -> PyResult<bool> {
    Ok(obj.getattr("storage_key")?.is_truthy()? || obj.getattr("url")?.is_truthy()?)
}
#[pyfunction]
fn panel_dict<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    let d = panel_base(obj)?;
    let digest = obj.getattr("content_digest")?;
    if digest.is_truthy()? {
        d.set_item("content_digest", digest)?;
    }
    Ok(d)
}
#[pyfunction]
fn to_ref<'p>(obj: &Obj<'p>, kind: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = copy_attrs(obj, &["storage_key", "url"])?;
    d.set_item("kind", kind)?;
    let source = obj.getattr("derived_from")?;
    if source.is_truthy()? {
        d.set_item("derived_from", source)?;
    } else {
        d.set_item(
            "derived_from",
            format!(
                "parzifal:{}:{}",
                obj.getattr("slot")?,
                obj.getattr("label")?
            ),
        )?;
    }
    build(obj.py(), "ElementRef", &d)
}
#[pyfunction]
fn panel_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut errs = Vec::new();
    let slot = obj.getattr("slot")?;
    if !PyTuple::new(obj.py(), ["angle", "expression", "wardrobe", "detail"])?.contains(&slot)? {
        errs.push(format!("SheetPanel.slot 미지원: {slot}"));
    }
    if !obj.getattr("label")?.is_truthy()? {
        errs.push("SheetPanel.label 없음".into());
    }
    Ok(errs)
}
#[pyfunction]
fn _panel_from_dict<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    let kw = PyDict::new(py);
    for (f, default) in [
        ("slot", "angle"),
        ("label", ""),
        ("engine", ""),
        ("derived_from", ""),
    ] {
        kw.set_item(f, text(&get(value, f)?, default)?)?;
    }
    for f in ["storage_key", "url"] {
        kw.set_item(f, get(value, f)?)?;
    }
    let mut digest = none(py);
    for f in ["content_digest", "sha256", "digest"] {
        digest = get(value, f)?;
        if digest.is_truthy()? {
            break;
        }
    }
    if digest.is_truthy()? {
        let s = digest.str()?;
        if s.call_method1("startswith", ("sha256:",))?.is_truthy()? {
            kw.set_item("content_digest", s)?;
        } else {
            kw.set_item("content_digest", format!("sha256:{s}"))?;
        }
    }
    build(py, "SheetPanel", &kw)
}
#[pyfunction]
fn _panels<'p>(raw: &Obj<'p>) -> PyResult<Bound<'p, PyList>> {
    let out = PyList::empty(raw.py());
    let t = typ(raw.py(), "SheetPanel")?;
    if raw.is_truthy()? {
        for v in raw.try_iter()? {
            let v = v?;
            if v.is_instance(&t)? {
                out.append(v)?;
            } else if v.is_instance_of::<PyDict>() {
                out.append(_panel_from_dict(&v)?)?;
            }
        }
    }
    Ok(out)
}
#[pyfunction(signature=(raw,*,include_digest))]
fn _panels_to_dict<'p>(raw: &Obj<'p>, include_digest: &Obj<'p>) -> PyResult<Bound<'p, PyList>> {
    let out = PyList::empty(raw.py());
    for p in _panels(raw)?.iter() {
        let row = panel_base(&p)?;
        if include_digest.is_truthy()? {
            let d = p.getattr("content_digest")?;
            if d.is_truthy()? {
                row.set_item("content_digest", &d)?;
                row.set_item("sha256", d)?;
            }
        }
        out.append(row)?;
    }
    Ok(out)
}
fn serialized_panels<'p>(obj: &Obj<'p>, field: &str, digest: bool) -> PyResult<Bound<'p, PyList>> {
    _panels_to_dict(
        &obj.getattr(field)?,
        digest.into_pyobject(obj.py())?.as_any(),
    )
}
#[pyfunction]
fn char_hero<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let panels = _panels(&obj.getattr("angles")?)?;
    for p in panels.iter() {
        if p.getattr("label")?.eq("front")? && p.getattr("has_image")?.is_truthy()? {
            return Ok(p);
        }
    }
    for p in panels.iter() {
        if p.getattr("has_image")?.is_truthy()? {
            return Ok(p);
        }
    }
    Ok(none(obj.py()))
}
#[pyfunction]
fn product_hero<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    for p in _panels(&obj.getattr("angles")?)?.iter() {
        if p.getattr("has_image")?.is_truthy()? {
            return Ok(p);
        }
    }
    Ok(none(obj.py()))
}
#[pyfunction]
fn approved_panels<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyList>> {
    let out = PyList::empty(obj.py());
    for f in ["angles", "expressions"] {
        for p in _panels(&obj.getattr(f)?)?.iter() {
            if p.getattr("has_image")?.is_truthy()? {
                out.append(p)?;
            }
        }
    }
    Ok(out)
}
fn hero_ref<'p>(obj: &Obj<'p>, kind: &str) -> PyResult<Obj<'p>> {
    let hero = obj.call_method0("hero_panel")?;
    if hero.is_truthy()? {
        hero.call_method1("to_ref", (kind,))
    } else {
        Ok(none(obj.py()))
    }
}
#[pyfunction]
fn to_character_lock<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let kw = copy_attrs(obj, &["persona_id"])?;
    kw.set_item("hero_cut", hero_ref(obj, "character")?)?;
    let sheet = PyDict::new(py);
    sheet.call_method1("update", (obj.getattr("identity")?,))?;
    sheet.set_item("narrow_target", obj.getattr("narrow_target")?)?;
    kw.set_item("sheet", sheet)?;
    kw.set_item("wardrobe", dict_copy(&obj.getattr("wardrobe")?)?)?;
    build(py, "CharacterLock", &kw)
}
#[pyfunction]
fn to_product_lock<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(obj.py());
    kw.set_item("hero_cut", hero_ref(obj, "product")?)?;
    kw.set_item("sheet", dict_copy(&obj.getattr("sheet")?)?)?;
    build(obj.py(), "ProductLock", &kw)
}
#[pyfunction]
fn char_validate<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyList>> {
    let out = PyList::empty(obj.py());
    if !obj.getattr("persona_id")?.is_truthy()? {
        out.append("CharacterMasterSheet.persona_id 없음")?;
    }
    for f in ["angles", "expressions"] {
        for p in _panels(&obj.getattr(f)?)?.iter() {
            out.call_method1("extend", (p.call_method0("validate")?,))?;
        }
    }
    Ok(out)
}
fn write_character<'p>(c: &Obj<'p>, for_master: bool) -> PyResult<Bound<'p, PyDict>> {
    let d = copy_attrs(c, &["persona_id"])?;
    for f in [
        "identity",
        "narrow_target",
        "angles",
        "expressions",
        "wardrobe",
    ] {
        let v = if f == "angles" || f == "expressions" {
            serialized_panels(c, f, for_master)?.into_any()
        } else {
            let v = c.getattr(f)?;
            if for_master {
                v
            } else {
                dict_copy(&v)?
            }
        };
        d.set_item(f, v)?;
    }
    for f in ["role", "kind"] {
        let v = c.getattr(f)?;
        if v.is_truthy()? {
            d.set_item(f, v.str()?)?;
        }
    }
    Ok(d)
}
#[pyfunction]
fn char_dict<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    write_character(obj, false)
}
#[pyfunction]
fn _character_to_dict<'p>(character: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    write_character(character, true)
}
fn read_character<'p>(class: &Obj<'p>, d: &Obj<'p>, fallback: &Obj<'p>) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(d.py());
    let id = get(d, "persona_id")?;
    kw.set_item(
        "persona_id",
        if id.is_truthy()? {
            id.str()?
        } else {
            fallback.str()?
        },
    )?;
    for f in ["identity", "narrow_target", "wardrobe"] {
        kw.set_item(f, or_dict(&get(d, f)?)?)?;
    }
    for f in ["angles", "expressions"] {
        kw.set_item(f, _panels(&get(d, f)?)?)?;
    }
    for f in ["role", "kind"] {
        kw.set_item(f, text(&get(d, f)?, "")?)?;
    }
    class.call((), Some(&kw))
}
#[pyfunction]
fn char_from<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    read_character(cls, &or_dict(d)?, PyString::new(cls.py(), "").as_any())
}
#[pyfunction]
fn _characters_to_dict<'p>(characters: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    let py = characters.py();
    let out = PyDict::new(py);
    let t = typ(py, "CharacterMasterSheet")?;
    for pair in characters.call_method0("items")?.try_iter()? {
        let pair = pair?;
        let c = pair.get_item(1)?;
        if c.is_instance(&t)? {
            out.set_item(pair.get_item(0)?, write_character(&c, true)?)?;
        }
    }
    Ok(out)
}
#[pyfunction]
fn _characters_from_dict<'p>(value: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    let out = PyDict::new(value.py());
    let t = typ(value.py(), "CharacterMasterSheet")?;
    if !value.is_instance_of::<PyDict>() {
        return Ok(out);
    }
    for pair in value.call_method0("items")?.try_iter()? {
        let pair = pair?;
        let id = pair.get_item(0)?;
        let c = pair.get_item(1)?;
        let c = if c.is_instance_of::<PyDict>() {
            c
        } else {
            PyDict::new(value.py()).into_any()
        };
        out.set_item(id.str()?, read_character(&t, &c, &id)?)?;
    }
    Ok(out)
}
#[pyfunction]
fn _product_to_dict<'p>(product: &Obj<'p>) -> PyResult<Obj<'p>> {
    if product.is_none() {
        return Ok(product.clone());
    }
    let d = copy_attrs(product, &["sku"])?;
    d.set_item("angles", serialized_panels(product, "angles", true)?)?;
    d.set_item("sheet", product.getattr("sheet")?)?;
    Ok(d.into_any())
}
#[pyfunction]
fn _product_from_dict<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    if !value.is_instance_of::<PyDict>() {
        return Ok(none(value.py()));
    }
    let kw = PyDict::new(value.py());
    kw.set_item("sku", text(&get(value, "sku")?, "")?)?;
    kw.set_item("angles", _panels(&get(value, "angles")?)?)?;
    kw.set_item("sheet", or_dict(&get(value, "sheet")?)?)?;
    build(value.py(), "ProductMasterSheet", &kw)
}
#[pyfunction]
fn _bg_to_dict<'p>(bg: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    let out = PyDict::new(bg.py());
    if !bg.is_instance_of::<PyDict>() {
        return Ok(out);
    }
    out.set_item("text_lock", bg.call_method1("get", ("text_lock", ""))?)?;
    let r = get(bg, "ref")?;
    if r.is_instance(&typ(bg.py(), "SheetPanel")?)? {
        out.set_item(
            "ref",
            copy_attrs(&r, &["slot", "label", "storage_key", "url"])?,
        )?;
    } else if r.is_instance_of::<PyDict>() {
        out.set_item("ref", r)?;
    }
    Ok(out)
}
#[pyfunction]
fn _bg_from_dict<'p>(bg: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    let out = PyDict::new(bg.py());
    if !bg.is_instance_of::<PyDict>() {
        return Ok(out);
    }
    out.set_item("text_lock", text(&get(bg, "text_lock")?, "")?)?;
    let r = get(bg, "ref")?;
    if r.is_instance_of::<PyDict>() {
        let kw = PyDict::new(bg.py());
        for (f, fallback) in [("slot", "detail"), ("label", "bg")] {
            kw.set_item(f, text(&get(&r, f)?, fallback)?)?;
        }
        for f in ["storage_key", "url"] {
            kw.set_item(f, get(&r, f)?)?;
        }
        out.set_item("ref", build(bg.py(), "SheetPanel", &kw)?)?;
    }
    Ok(out)
}
#[pyfunction]
fn is_approved(obj: &Obj<'_>) -> PyResult<bool> {
    obj.getattr("status")?.eq("approved")
}
#[pyfunction]
fn character<'p>(obj: &Obj<'p>, persona_id: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    if !persona_id.is_truthy()? {
        return Ok(none(py));
    }
    let c = obj
        .getattr("characters")?
        .call_method1("get", (persona_id,))?;
    if c.is_instance(&typ(py, "CharacterMasterSheet")?)? {
        Ok(c)
    } else {
        Ok(none(py))
    }
}
fn empty() -> Py<PyAny> {
    Python::attach(|py| PyString::new(py, "").into_any().unbind())
}
#[pyfunction(signature=(obj,persona_id=empty()),text_signature="(obj, persona_id='')")]
fn approved_refs<'p>(obj: &Obj<'p>, persona_id: Py<PyAny>) -> PyResult<Bound<'p, PyList>> {
    let py = obj.py();
    let out = PyList::empty(py);
    if !obj.getattr("is_approved")?.is_truthy()? {
        return Ok(out);
    }
    for (kind, c) in [
        ("character", obj.call_method1("character", (persona_id,))?),
        ("product", obj.getattr("product")?),
    ] {
        if !c.is_none() {
            let h = c.call_method0("hero_panel")?;
            if h.is_truthy()? {
                out.append(h.call_method1("to_ref", (kind,))?)?;
            }
        }
    }
    let bg = obj.getattr("background")?;
    if bg.is_instance_of::<PyDict>() {
        let r = get(&bg, "ref")?;
        if r.is_instance(&typ(py, "SheetPanel")?)? && r.getattr("has_image")?.is_truthy()? {
            out.append(r.call_method1("to_ref", ("background",))?)?;
        } else {
            let reference = background_wire_ref(&r)?;
            if !reference.is_none() {
                out.append(reference)?;
            }
        }
    }
    Ok(out)
}
#[pyfunction(signature=(obj,persona_id=empty()),text_signature="(obj, persona_id='')")]
fn constraint_prompt(obj: &Obj<'_>, persona_id: Py<PyAny>) -> PyResult<String> {
    if !obj.getattr("is_approved")?.is_truthy()? {
        return Ok(String::new());
    }
    let c = obj.call_method1("character", (persona_id,))?;
    if c.is_none() {
        return Ok(String::new());
    }
    let wr = or_dict(&c.getattr("wardrobe")?)?;
    let mut parts = Vec::new();
    let outfit = get(&wr, "outfit")?;
    if outfit.is_truthy()? {
        parts.push(format!("복장 유지: {outfit}"));
    }
    let forbidden = get(&wr, "forbidden")?;
    if forbidden.is_truthy()? {
        let items = forbidden
            .try_iter()?
            .map(|x| x?.str()?.extract::<String>())
            .collect::<PyResult<Vec<_>>>()?;
        parts.push(format!("금지: {}", items.join(", ")));
    }
    let act = get(&or_dict(&c.getattr("narrow_target")?)?, "activity_context")?;
    if act.is_truthy()? {
        parts.push(format!("활동맥락: {act}"));
    }
    Ok(if parts.is_empty() {
        String::new()
    } else {
        format!("{} · 락된 마스터시트 정체성 유지.", parts.join(" · "))
    })
}
fn background_wire_ref<'p>(r: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = r.py();
    if r.is_instance_of::<PyDict>()
        && (get(r, "storage_key")?.is_truthy()? || get(r, "url")?.is_truthy()?)
    {
        let kw = PyDict::new(py);
        kw.set_item("kind", "background")?;
        kw.set_item("storage_key", get(r, "storage_key")?)?;
        kw.set_item("url", get(r, "url")?)?;
        build(py, "ElementRef", &kw)
    } else {
        Ok(none(py))
    }
}
#[pyfunction]
fn to_element_locks<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let chars = PyDict::new(py);
    let t = typ(py, "CharacterMasterSheet")?;
    for p in obj
        .getattr("characters")?
        .call_method0("items")?
        .try_iter()?
    {
        let p = p?;
        let c = p.get_item(1)?;
        if c.is_instance(&t)? {
            chars.set_item(p.get_item(0)?, c.call_method0("to_character_lock")?)?;
        }
    }
    let bg = obj.getattr("background")?;
    let bg = if bg.is_instance_of::<PyDict>() {
        let r = get(&bg, "ref")?;
        let kw = PyDict::new(py);
        kw.set_item(
            "hero_cut",
            if r.is_instance(&typ(py, "SheetPanel")?)? {
                r.call_method1("to_ref", ("background",))?
            } else {
                background_wire_ref(&r)?
            },
        )?;
        kw.set_item("text_lock", text(&get(&bg, "text_lock")?, "")?)?;
        build(py, "BackgroundLock", &kw)?
    } else {
        none(py)
    };
    let kw = copy_attrs(obj, &["status", "authored_by"])?;
    kw.set_item("characters", chars)?;
    let product = obj.getattr("product")?;
    kw.set_item(
        "product",
        if product.is_none() {
            product
        } else {
            product.call_method0("to_product_lock")?
        },
    )?;
    kw.set_item("background", bg)?;
    build(py, "ElementLocks", &kw)
}
#[pyfunction]
fn master_validate<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyList>> {
    let py = obj.py();
    let errs = PyList::empty(py);
    let status = obj.getattr("status")?;
    if !typ(py, "SHEET_STATUSES")?.contains(&status)? {
        errs.append(format!("status 미지원: {status}"))?;
    }
    let t = typ(py, "CharacterMasterSheet")?;
    let chars = obj.getattr("characters")?;
    for c in chars.call_method0("values")?.try_iter()? {
        let c = c?;
        if c.is_instance(&t)? {
            errs.call_method1("extend", (c.call_method0("validate")?,))?;
        }
    }
    if obj.getattr("is_approved")?.is_truthy()? {
        let mut has = false;
        for c in chars.call_method0("values")?.try_iter()? {
            let c = c?;
            if c.is_instance(&t)? && !c.call_method0("hero_panel")?.is_none() {
                has = true;
                break;
            }
        }
        if !has {
            errs.append("approved인데 승인된 캐릭터 hero 패널 없음")?;
        }
    }
    Ok(errs)
}
fn history<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    if v.is_truthy()? {
        v.py().get_type::<PyList>().call1((v,))
    } else {
        Ok(PyList::empty(v.py()).into_any())
    }
}
#[pyfunction]
fn master_dict<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    let d = copy_attrs(
        obj,
        &[
            "listing_slug",
            "master_id",
            "version",
            "status",
            "authored_by",
            "engine",
        ],
    )?;
    d.set_item(
        "characters",
        _characters_to_dict(&obj.getattr("characters")?)?,
    )?;
    d.set_item("product", _product_to_dict(&obj.getattr("product")?)?)?;
    d.set_item("background", _bg_to_dict(&obj.getattr("background")?)?)?;
    d.set_item(
        "version_history",
        history(&obj.getattr("version_history")?)?,
    )?;
    for f in ["workspace_id", "run_id"] {
        let v = obj.getattr(f)?;
        if v.is_truthy()? {
            d.set_item(f, v.str()?)?;
        }
    }
    Ok(d)
}
#[pyfunction]
fn master_from<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let d = or_dict(d)?;
    let kw = PyDict::new(py);
    for f in [
        "listing_slug",
        "master_id",
        "authored_by",
        "engine",
        "workspace_id",
        "run_id",
    ] {
        kw.set_item(f, text(&get(&d, f)?, "")?)?;
    }
    kw.set_item("status", text(&get(&d, "status")?, "draft")?)?;
    let version = get(&d, "version")?;
    if version.is_truthy()? {
        kw.set_item(
            "version",
            py.get_type::<pyo3::types::PyInt>().call1((version,))?,
        )?;
    } else {
        kw.set_item("version", 0)?;
    }
    kw.set_item(
        "characters",
        _characters_from_dict(&get(&d, "characters")?)?,
    )?;
    kw.set_item("product", _product_from_dict(&get(&d, "product")?)?)?;
    kw.set_item("background", _bg_from_dict(&get(&d, "background")?)?)?;
    kw.set_item("version_history", history(&get(&d, "version_history")?)?)?;
    cls.call((), Some(&kw))
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    for (path, names) in [
        ("typing", &["Optional"][..]),
        ("dataclasses", &["field", "dataclass"][..]),
        (
            "hiob_contracts.element_locks",
            &[
                "ElementLocks",
                "ElementRef",
                "CharacterLock",
                "ProductLock",
                "BackgroundLock",
            ][..],
        ),
    ] {
        let src = py.import(path)?;
        for &n in names {
            m.add(n, src.getattr(n)?)?;
        }
    }
    m.add(
        "CHARACTER_ANGLES",
        PyTuple::new(py, ["front", "3-4", "side", "back", "full-body", "detail"])?,
    )?;
    m.add(
        "PRODUCT_ANGLES",
        PyTuple::new(py, ["front", "3-4", "back", "detail", "pour"])?,
    )?;
    m.add(
        "EXPRESSIONS",
        PyTuple::new(py, ["neutral", "happy", "surprised", "focused", "smile"])?,
    )?;
    m.add("SHEET_STATUSES", PyTuple::new(py, ["draft", "approved"])?)?;
    frozen_classes(m, include_str!("schema/parzifal_master_sheet.json"))?;
    m.add_function(wrap_pyfunction!(_panel_from_dict, m)?)?;
    m.add_function(wrap_pyfunction!(_panels, m)?)?;
    m.add_function(wrap_pyfunction!(_panels_to_dict, m)?)?;
    m.add_function(wrap_pyfunction!(_character_to_dict, m)?)?;
    m.add_function(wrap_pyfunction!(_characters_to_dict, m)?)?;
    m.add_function(wrap_pyfunction!(_characters_from_dict, m)?)?;
    m.add_function(wrap_pyfunction!(_product_to_dict, m)?)?;
    m.add_function(wrap_pyfunction!(_product_from_dict, m)?)?;
    m.add_function(wrap_pyfunction!(_bg_to_dict, m)?)?;
    m.add_function(wrap_pyfunction!(_bg_from_dict, m)?)?;
    for (class, name, func, decorator) in [
        (
            "SheetPanel",
            "has_image",
            wrap_pyfunction!(panel_has_image, m)?,
            Some("property"),
        ),
        (
            "SheetPanel",
            "to_dict",
            wrap_pyfunction!(panel_dict, m)?,
            None,
        ),
        ("SheetPanel", "to_ref", wrap_pyfunction!(to_ref, m)?, None),
        (
            "SheetPanel",
            "validate",
            wrap_pyfunction!(panel_validate, m)?,
            None,
        ),
        (
            "CharacterMasterSheet",
            "hero_panel",
            wrap_pyfunction!(char_hero, m)?,
            None,
        ),
        (
            "CharacterMasterSheet",
            "approved_panels",
            wrap_pyfunction!(approved_panels, m)?,
            None,
        ),
        (
            "CharacterMasterSheet",
            "to_character_lock",
            wrap_pyfunction!(to_character_lock, m)?,
            None,
        ),
        (
            "CharacterMasterSheet",
            "validate",
            wrap_pyfunction!(char_validate, m)?,
            None,
        ),
        (
            "CharacterMasterSheet",
            "to_dict",
            wrap_pyfunction!(char_dict, m)?,
            None,
        ),
        (
            "CharacterMasterSheet",
            "from_dict",
            wrap_pyfunction!(char_from, m)?,
            Some("classmethod"),
        ),
        (
            "ProductMasterSheet",
            "hero_panel",
            wrap_pyfunction!(product_hero, m)?,
            None,
        ),
        (
            "ProductMasterSheet",
            "to_product_lock",
            wrap_pyfunction!(to_product_lock, m)?,
            None,
        ),
        (
            "ParzifalMasterSheet",
            "is_approved",
            wrap_pyfunction!(is_approved, m)?,
            Some("property"),
        ),
        (
            "ParzifalMasterSheet",
            "character",
            wrap_pyfunction!(character, m)?,
            None,
        ),
        (
            "ParzifalMasterSheet",
            "approved_refs",
            wrap_pyfunction!(approved_refs, m)?,
            None,
        ),
        (
            "ParzifalMasterSheet",
            "constraint_prompt",
            wrap_pyfunction!(constraint_prompt, m)?,
            None,
        ),
        (
            "ParzifalMasterSheet",
            "to_element_locks",
            wrap_pyfunction!(to_element_locks, m)?,
            None,
        ),
        (
            "ParzifalMasterSheet",
            "validate",
            wrap_pyfunction!(master_validate, m)?,
            None,
        ),
        (
            "ParzifalMasterSheet",
            "to_dict",
            wrap_pyfunction!(master_dict, m)?,
            None,
        ),
        (
            "ParzifalMasterSheet",
            "from_dict",
            wrap_pyfunction!(master_from, m)?,
            Some("classmethod"),
        ),
    ] {
        let method = instance_method(m, class, name, func.into_any())?;
        let method = if let Some(n) = decorator {
            py.import("builtins")?.call_method1(n, (method,))?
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
    fn master_sheets_keep_sealed_panels_exact_personas_and_legacy_digests() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(MODULE)?;
            let cls = m.getattr("ParzifalMasterSheet")?;
            let cases = py.import("json")?.call_method1(
                "loads",
                (include_str!("../tests/native/parzifal-sheets.json"),),
            )?;
            for row in cases.try_iter()? {
                let row = row?;
                let master = cls.call_method1("from_dict", (row.get_item("raw")?,))?;
                assert!(master.call_method0("to_dict")?.eq(row.get_item("value")?)?);
                assert!(master
                    .call_method0("validate")?
                    .eq(row.get_item("errors")?)?);
                assert!(master
                    .call_method0("to_element_locks")?
                    .call_method0("to_dict")?
                    .eq(row.get_item("locks")?)?);
                for spec in row.get_item("calls")?.try_iter()? {
                    let spec = spec?;
                    let who = spec.get_item("person")?;
                    let refs = master.call_method1("approved_refs", (&who,))?;
                    let got = PyList::empty(py);
                    for r in refs.try_iter()? {
                        got.append(r?.call_method0("to_dict")?)?;
                    }
                    assert!(got.eq(spec.get_item("refs")?)?);
                    assert!(master
                        .call_method1("constraint_prompt", (&who,))?
                        .eq(spec.get_item("prompt")?)?);
                    let c = master.call_method1("character", (who,))?;
                    if !c.is_none() {
                        assert!(c.call_method0("to_dict")?.eq(spec.get_item("character")?)?);
                    } else {
                        assert!(spec.get_item("character")?.is_none());
                    }
                }
            }
            let bg = PyDict::new(py);
            let r = PyDict::new(py);
            r.set_item("storage_key", "approved/background.png")?;
            bg.set_item("ref", r)?;
            let kw = PyDict::new(py);
            kw.set_item("background", bg)?;
            kw.set_item("status", "approved")?;
            let raw = cls.call((), Some(&kw))?;
            let original = raw.call_method0("approved_refs")?;
            let bridged = raw
                .call_method0("to_element_locks")?
                .call_method0("approved_refs")?;
            assert_eq!(original.len()?, 1);
            assert!(original.eq(&bridged)?);
            Ok(())
        })
        .unwrap()
    }
}
