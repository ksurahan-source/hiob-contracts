use crate::classes::{frozen_classes, instance_method};
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{
    PyBool, PyBytes, PyCFunction, PyDict, PyFloat, PyInt, PyList, PySet, PyString, PyTuple,
};
type Obj<'p> = Bound<'p, PyAny>;
const SCRIPT: &str = "hiob_contracts.script_contract";
const PERSONAS: &str = "hiob_contracts.beat_personas";
const SHOTS: &str = "hiob_contracts.shot_list";
const ARES: &str = "hiob_contracts.ares_script_input";
fn attrs(m: &Bound<'_, PyModule>, source: &str, keys: &[&str]) -> PyResult<()> {
    let source = m.py().import(source)?;
    for &key in keys {
        m.add(key, source.getattr(key)?)?;
    }
    Ok(())
}
fn vocab(m: &Bound<'_, PyModule>, name: &str) -> PyResult<()> {
    let py = m.py();
    let defs = py
        .import("json")?
        .call_method1("loads", (include_str!("schema/script_vocabulary.json"),))?
        .get_item(name)?;
    for (key, v) in defs.cast::<PyDict>()? {
        let kind = v.get_item(0)?.extract::<String>()?;
        let raw = v.get_item(1)?;
        let value = match kind.as_str() {
            "dict" => raw,
            "tuple" => py.get_type::<PyTuple>().call1((raw,))?,
            _ => py
                .import("typing")?
                .getattr("Literal")?
                .get_item(py.get_type::<PyTuple>().call1((raw,))?)?,
        };
        m.add(key.extract::<String>()?, value)?;
    }
    Ok(())
}
fn put<'p>(
    m: &Bound<'p, PyModule>,
    class: &str,
    name: &str,
    deco: &str,
    f: Bound<'p, PyCFunction>,
) -> PyResult<()> {
    let v = instance_method(m, class, name, f.into_any())?;
    m.getattr(class)?.setattr(
        name,
        if deco.is_empty() {
            v
        } else {
            m.py().import("builtins")?.call_method1(deco, (v,))?
        },
    )
}
fn map<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    Ok(if v.is_truthy()? {
        v.clone()
    } else {
        PyDict::new(v.py()).into_any()
    })
}
fn lookup<'p>(v: &Obj<'p>, key: &str) -> PyResult<Obj<'p>> {
    v.call_method1("get", (key,))
}
fn optional<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    if !v.is_none() {
        let text = v.str()?.call_method0("strip")?;
        if text.is_truthy()? {
            return Ok(text);
        }
    }
    Ok(v.py().None().into_bound(v.py()))
}
fn default_str<'p>(v: Obj<'p>, default: &str) -> PyResult<Obj<'p>> {
    Ok(if v.is_truthy()? {
        v.str()?.into_any()
    } else {
        PyString::new(v.py(), default).into_any()
    })
}
fn fallback<'p>(d: &Obj<'p>, names: &[&str]) -> PyResult<Obj<'p>> {
    let mut v = d.py().None().into_bound(d.py());
    for &n in names {
        v = lookup(d, n)?;
        if v.is_truthy()? {
            break;
        }
    }
    Ok(v)
}
fn diagnostics(
    obj: &Obj<'_>,
    index: &Obj<'_>,
    missing: &str,
    wrong: &str,
) -> PyResult<Vec<String>> {
    let mut errors = vec![];
    if index.is_none() {
        errors.push(missing.to_owned())
    } else if !index.is_instance(&obj.py().get_type::<PyInt>())? {
        errors.push(format!("{wrong}: {}", index.repr()?))
    }
    Ok(errors)
}
#[pyfunction]
fn script_from_dict<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = map(d)?;
    let kw = PyDict::new(cls.py());
    for name in cls.getattr("__dataclass_fields__")?.try_iter()? {
        let n = name?.extract::<String>()?;
        kw.set_item(&n, default_str(lookup(&d, &n)?, "")?)?;
    }
    cls.call((), Some(&kw))
}
#[pyfunction]
fn is_grounded(obj: &Obj<'_>) -> PyResult<bool> {
    obj.getattr("quote")?.call_method0("strip")?.is_truthy()
}
#[pyfunction]
fn missing_fields(obj: &Obj<'_>) -> PyResult<Vec<&'static str>> {
    let mut fields = vec![];
    for name in ["who", "where", "moment", "failure", "why"] {
        if !obj.getattr(name)?.call_method0("strip")?.is_truthy()? {
            fields.push(name)
        }
    }
    Ok(fields)
}
#[pyfunction]
fn grade<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let g = obj
        .getattr("trauma_grade")?
        .call_method0("strip")?
        .call_method0("upper")?;
    if g.is_truthy()? {
        let first = g.get_item(0)?;
        if obj
            .py()
            .import(SCRIPT)?
            .getattr("TRAUMA_GRADES")?
            .contains(&first)?
        {
            return Ok(first);
        }
    }
    Ok(PyString::new(obj.py(), "").into_any())
}
#[pyfunction]
fn register_name<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let reg = obj.getattr("register")?;
    for n in obj
        .py()
        .import(SCRIPT)?
        .getattr("EMOTION_REGISTERS")?
        .try_iter()?
    {
        let n = n?;
        if reg.contains(&n)? {
            return Ok(n);
        }
    }
    Ok(PyString::new(obj.py(), "").into_any())
}
#[pyfunction]
fn story_function_counts<'p>(beat_personas: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    let d = PyDict::new(beat_personas.py());
    if beat_personas.is_truthy()? {
        for bp in beat_personas.try_iter()? {
            let key =
                default_str(lookup(&map(&bp?)?, "story_function")?, "")?.call_method0("strip")?;
            if key.is_truthy()? {
                let count = d.as_any().call_method1("get", (&key, 0))?.add(1)?;
                d.set_item(key, count)?;
            }
        }
    }
    Ok(d)
}
pub fn script(m: &Bound<'_, PyModule>) -> PyResult<()> {
    attrs(m, "dataclasses", &["dataclass", "field"])?;
    attrs(m, "typing", &["Optional"])?;
    vocab(m, "script_contract")?;
    frozen_classes(m, include_str!("schema/script_contract.json"))?;
    for name in [
        "AnchorVocPost",
        "TargetGrounding",
        "HookLogic",
        "BeatDirection",
        "TrustSlots",
    ] {
        put(
            m,
            name,
            "from_dict",
            "classmethod",
            wrap_pyfunction!(script_from_dict, m)?,
        )?;
    }
    put(
        m,
        "AnchorVocPost",
        "is_grounded",
        "property",
        wrap_pyfunction!(is_grounded, m)?,
    )?;
    put(
        m,
        "TargetGrounding",
        "missing_fields",
        "",
        wrap_pyfunction!(missing_fields, m)?,
    )?;
    put(
        m,
        "HookLogic",
        "grade",
        "property",
        wrap_pyfunction!(grade, m)?,
    )?;
    put(
        m,
        "HookLogic",
        "register_name",
        "property",
        wrap_pyfunction!(register_name, m)?,
    )?;
    m.add_function(wrap_pyfunction!(story_function_counts, m)?)
}
#[pyfunction]
fn ares_validate(obj: &Obj<'_>) -> PyResult<Vec<&'static str>> {
    let mut errs = vec![];
    if !obj.getattr("brand_slug")?.is_truthy()? {
        errs.push("AresScriptInput.brand_slug 필수")
    }
    if !obj.getattr("protagonist_name")?.is_truthy()? {
        errs.push("AresScriptInput.protagonist_name 필수 (casting anchor)")
    }
    for k in ["voc_core_pain", "target_pain", "target_jtbd"] {
        if obj.getattr(k)?.is_truthy()? {
            return Ok(errs);
        }
    }
    errs.push("AresScriptInput: 최소 1개의 grounding fact 필요 (pain/jtbd/voc_core_pain)");
    Ok(errs)
}
#[pyfunction]
fn as_dict<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.py()
        .import("dataclasses")?
        .call_method1("asdict", (obj,))
}
#[pyfunction]
fn ares_from_dict<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let d = map(d)?;
    let kw = PyDict::new(py);
    for key in py
        .import(ARES)?
        .getattr("AresScriptInput")?
        .getattr("__dataclass_fields__")?
        .try_iter()?
    {
        let key = key?.extract::<String>()?;
        let value = lookup(&d, &key)?;
        let value = match key.as_str() {
            "brand_slug" => default_str(value, "")?,
            "locale" => default_str(value, "ko")?,
            "voc_real_quotes" => d.call_method1("get", (&key, PyList::empty(py)))?,
            "protagonist_age" if !value.is_none() => {
                py.get_type::<PyInt>().call1((d.get_item(&key)?,))?
            }
            _ => value,
        };
        kw.set_item(key, value)?;
    }
    cls.call((), Some(&kw))
}
#[pyfunction]
fn ares_script_input_schema_digest(py: Python<'_>) -> PyResult<Obj<'_>> {
    let m = py.import(ARES)?;
    let schema = PyDict::new(py);
    for f in m
        .call_method1("fields", (m.getattr("AresScriptInput")?,))?
        .try_iter()?
    {
        let f = f?;
        schema.set_item(f.getattr("name")?, f.getattr("type")?.str()?)?;
    }
    m.call_method1(
        "sha256_digest",
        (m.call_method1("canonical_json", (schema,))?,),
    )
}
pub fn ares(m: &Bound<'_, PyModule>) -> PyResult<()> {
    attrs(
        m,
        "dataclasses",
        &["dataclass", "field", "asdict", "fields"],
    )?;
    attrs(m, "typing", &["Optional"])?;
    attrs(
        m,
        "hiob_contracts.factory.digest",
        &["canonical_json", "sha256_digest"],
    )?;
    frozen_classes(m, include_str!("schema/ares_script_input.json"))?;
    put(
        m,
        "AresScriptInput",
        "from_dict",
        "classmethod",
        wrap_pyfunction!(ares_from_dict, m)?,
    )?;
    put(
        m,
        "AresScriptInput",
        "to_dict",
        "",
        wrap_pyfunction!(as_dict, m)?,
    )?;
    put(
        m,
        "AresScriptInput",
        "validate",
        "",
        wrap_pyfunction!(ares_validate, m)?,
    )?;
    m.add_function(wrap_pyfunction!(ares_script_input_schema_digest, m)?)
}
#[pyfunction]
fn _s<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    optional(v)
}
#[pyfunction]
fn _safe_int<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = v.py();
    if v.is_none() || v.is_instance_of::<PyBool>() {
        return Ok(py.None().into_bound(py));
    }
    if v.is_instance_of::<PyInt>() {
        return Ok(v.clone());
    }
    let convert = || {
        let arg = if v.is_instance_of::<PyFloat>() {
            py.get_type::<PyFloat>().call1((v,))?
        } else {
            v.str()?.call_method0("strip")?
        };
        py.get_type::<PyInt>().call1((arg,))
    };
    match convert() {
        Err(e) if e.is_instance_of::<PyValueError>(py) || e.is_instance_of::<PyTypeError>(py) => {
            Ok(py.None().into_bound(py))
        }
        r => r,
    }
}
#[pyfunction]
fn is_social_proof(obj: &Obj<'_>) -> PyResult<bool> {
    let mode = obj.getattr("render_mode")?;
    Ok(
        (mode.is_truthy()? && mode.call_method0("lower")?.eq("social_proof")?)
            || obj.getattr("social_proof_style")?.is_truthy()?,
    )
}
#[pyfunction]
fn normalized_render_mode<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let rm = obj.getattr("render_mode")?;
    if !rm.is_truthy()? {
        return Ok(py.None().into_bound(py));
    }
    let key = rm.call_method0("strip")?.call_method0("lower")?;
    py.import(PERSONAS)?
        .getattr("_RENDER_ALIASES")?
        .call_method1("get", (&key, &key))
}
#[pyfunction]
fn persona_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    diagnostics(
        obj,
        &obj.getattr("beat_index")?,
        "beat_index 없음 (Athena 정렬 결박 필수)",
        "beat_index 정수 아님",
    )
}
#[pyfunction(signature=(cls,d,*,beat_index=None))]
fn persona_from_dict<'p>(
    cls: &Obj<'p>,
    d: &Obj<'p>,
    beat_index: Option<&Obj<'p>>,
) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let m = py.import(PERSONAS)?;
    let d = map(d)?;
    let kw = PyDict::new(py);
    let source = lookup(&d, "beat_index")?;
    let fallback = beat_index
        .cloned()
        .unwrap_or_else(|| py.None().into_bound(py));
    let bi = m.call_method1(
        "_safe_int",
        (if source.is_none() { &fallback } else { &source },),
    )?;
    kw.set_item("beat_index", if bi.is_none() { fallback } else { bi })?;
    for (name, keys) in [
        ("persona_id", &["persona_id", "id"][..]),
        ("emotion", &["emotion", "realm", "six_realm"][..]),
        ("face_lock_id", &["face_lock_id", "voice_face_lock"][..]),
    ] {
        kw.set_item(name, m.call_method1("_s", (self::fallback(&d, keys)?,))?)?;
    }
    for name in [
        "render_mode",
        "scene_type",
        "social_proof_style",
        "gender",
        "role",
        "body",
        "image",
        "wardrobe",
        "setting",
        "voice_persona",
    ] {
        kw.set_item(name, m.call_method1("_s", (lookup(&d, name)?,))?)?;
    }
    let acc = lookup(&d, "locks_accessories")?;
    let mut accessories = Vec::new();
    if acc.is_truthy()? {
        let acc = if acc.is_instance_of::<PyString>() || acc.is_instance_of::<PyBytes>() {
            PyTuple::new(py, [acc])?.into_any()
        } else {
            acc
        };
        for a in acc.try_iter()? {
            let a = m.call_method1("_s", (a?,))?;
            if a.is_truthy()? {
                accessories.push(a)
            }
        }
    }
    kw.set_item("locks_accessories", PyTuple::new(py, accessories)?)?;
    cls.call((), Some(&kw))
}
fn for_index<'p>(items: Obj<'p>, index: &Obj<'p>) -> PyResult<Obj<'p>> {
    for item in items.try_iter()? {
        let item = item?;
        if item.getattr("beat_index")?.eq(index)? {
            return Ok(item);
        }
    }
    Ok(items.py().None().into_bound(items.py()))
}
#[pyfunction]
fn by_beat<'p>(obj: &Obj<'p>, beat_index: &Obj<'p>) -> PyResult<Obj<'p>> {
    for_index(obj.getattr("personas")?, beat_index)
}
#[pyfunction]
fn personas_len(obj: &Obj<'_>) -> PyResult<usize> {
    obj.getattr("personas")?.len()
}
#[pyfunction]
fn personas_iter<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    Ok(obj.getattr("personas")?.try_iter()?.into_any())
}
fn sequence_validation<'p>(
    items: Obj<'p>,
    duplicate: &str,
    errors: impl Fn(&Obj<'p>) -> PyResult<Obj<'p>>,
) -> PyResult<Obj<'p>> {
    let py = items.py();
    let out = PyList::empty(py);
    let indices = PySet::empty(py)?;
    let mut count = 0;
    for item in items.try_iter()? {
        let item = item?;
        out.call_method1("extend", (errors(&item)?,))?;
        let bi = item.getattr("beat_index")?;
        if !bi.is_none() {
            count += 1;
            indices.add(bi)?;
        }
    }
    if count != indices.len() {
        out.append(duplicate)?;
    }
    Ok(out.into_any())
}
#[pyfunction]
fn personas_validate<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    sequence_validation(
        obj.getattr("personas")?,
        "beat_index 중복 (persona 정렬 붕괴)",
        |p| p.call_method0("validate"),
    )
}
#[pyfunction]
fn personas_from_list<'p>(cls: &Obj<'p>, items: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let kind = py.import(PERSONAS)?.getattr("BeatPersona")?;
    let mut result = vec![];
    if items.is_truthy()? {
        for (i, d) in items.try_iter()?.enumerate() {
            let d = d?;
            if d.is_instance(&kind)? {
                result.push(d)
            } else if d.is_instance_of::<PyDict>() {
                let kw = PyDict::new(py);
                kw.set_item("beat_index", i)?;
                result.push(kind.call_method("from_dict", (d,), Some(&kw))?);
            }
        }
    }
    let args = PyDict::new(py);
    args.set_item("personas", PyTuple::new(py, result)?)?;
    cls.call((), Some(&args))
}
#[pyfunction]
fn to_list<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let out = PyList::empty(obj.py());
    for p in obj.getattr("personas")?.try_iter()? {
        out.append(p?.call_method0("to_dict")?)?;
    }
    Ok(out.into_any())
}
pub fn personas(m: &Bound<'_, PyModule>) -> PyResult<()> {
    attrs(m, "dataclasses", &["dataclass", "asdict"])?;
    attrs(m, "typing", &["Any", "Optional"])?;
    vocab(m, "beat_personas")?;
    frozen_classes(m, include_str!("schema/beat_personas.json"))?;
    m.add_function(wrap_pyfunction!(_s, m)?)?;
    m.add_function(wrap_pyfunction!(_safe_int, m)?)?;
    for (name, deco, f) in [
        (
            "is_social_proof",
            "property",
            wrap_pyfunction!(is_social_proof, m)?,
        ),
        (
            "normalized_render_mode",
            "",
            wrap_pyfunction!(normalized_render_mode, m)?,
        ),
        ("validate", "", wrap_pyfunction!(persona_validate, m)?),
        (
            "from_dict",
            "classmethod",
            wrap_pyfunction!(persona_from_dict, m)?,
        ),
        ("to_dict", "", wrap_pyfunction!(as_dict, m)?),
    ] {
        put(m, "BeatPersona", name, deco, f)?;
    }
    for (name, deco, f) in [
        ("__len__", "", wrap_pyfunction!(personas_len, m)?),
        ("__iter__", "", wrap_pyfunction!(personas_iter, m)?),
        ("by_beat", "", wrap_pyfunction!(by_beat, m)?),
        ("validate", "", wrap_pyfunction!(personas_validate, m)?),
        (
            "from_list",
            "classmethod",
            wrap_pyfunction!(personas_from_list, m)?,
        ),
        ("to_list", "", wrap_pyfunction!(to_list, m)?),
    ] {
        put(m, "BeatPersonas", name, deco, f)?;
    }
    Ok(())
}
#[pyfunction]
fn _shot_validation_errors(shot: &Obj<'_>) -> PyResult<Vec<String>> {
    let idx = shot.getattr("beat_index")?;
    let mut errs = diagnostics(
        shot,
        &idx,
        "shot.beat_index 없음 (정렬 결박 필수)",
        "shot.beat_index 정수 아님",
    )?;
    let dur = shot.getattr("duration_ms")?;
    if !dur.is_none() && dur.le(0)? {
        errs.push(format!("beat {idx}: duration_ms must be positive"))
    }
    let size = shot.getattr("shot_size")?;
    let lens = shot.getattr("lens")?;
    if lens.eq("macro")? && !PySet::new(shot.py(), ["ecu", "cu", "insert"])?.contains(&size)? {
        errs.push(format!(
            "beat {idx}: macro lens conflicts with shot_size={size}"
        ))
    }
    if size.eq("wide")? && PySet::new(shot.py(), ["85", "macro"])?.contains(&lens)? {
        errs.push(format!("beat {idx}: wide shot conflicts with lens={lens}"))
    }
    let cue = default_str(shot.getattr("continuity_cue")?, "")?.call_method0("lower")?;
    let dir = shot.getattr("direction")?;
    if (dir.eq("camera_left")? && cue.contains("from_right")?)
        || (dir.eq("camera_right")? && cue.contains("from_left")?)
    {
        errs.push(format!(
            "beat {idx}: direction conflicts with continuity cue"
        ));
    }
    Ok(errs)
}
#[pyfunction]
fn shot_len(obj: &Obj<'_>) -> PyResult<usize> {
    obj.getattr("shots")?.len()
}
#[pyfunction]
fn shot_iter<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    Ok(obj.getattr("shots")?.try_iter()?.into_any())
}
#[pyfunction]
fn shot_for_beat<'p>(obj: &Obj<'p>, beat_index: &Obj<'p>) -> PyResult<Obj<'p>> {
    for_index(obj.getattr("shots")?, beat_index)
}
#[pyfunction]
fn shot_validate<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let m = obj.py().import(SHOTS)?;
    sequence_validation(
        obj.getattr("shots")?,
        "beat_index 중복 (정렬 붕괴)",
        |s| m.call_method1("_shot_validation_errors", (s,)),
    )
}
#[pyfunction]
fn shots_from_list<'p>(cls: &Obj<'p>, shots_list: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let typ = py.import(SHOTS)?.getattr("ShotMetadata")?;
    let mut out = vec![];
    if shots_list.is_truthy()? {
        for d in shots_list.try_iter()? {
            let d = d?;
            if d.is_instance(&typ)? {
                out.push(d);
                continue;
            }
            if !d.is_instance_of::<PyDict>() {
                continue;
            }
            let kw = PyDict::new(py);
            for k in typ.getattr("__dataclass_fields__")?.try_iter()? {
                let key = k?.extract::<String>()?;
                let v = lookup(&d, &key)?;
                let v = match key.as_str() {
                    "beat_index" => {
                        if v.is_truthy()? {
                            py.get_type::<PyInt>().call1((v,))?
                        } else {
                            PyInt::new(py, 0_i32).into_any()
                        }
                    }
                    "policy_flags" => {
                        if v.is_truthy()? {
                            py.get_type::<PyTuple>().call1((v,))?
                        } else {
                            PyTuple::empty(py).into_any()
                        }
                    }
                    _ => v,
                };
                kw.set_item(key, v)?;
            }
            out.push(typ.call((), Some(&kw))?);
        }
    }
    let kw = PyDict::new(py);
    kw.set_item("shots", PyTuple::new(py, out)?)?;
    cls.call((), Some(&kw))
}
#[pyfunction]
fn shots_to_dict<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let m = py.import(SHOTS)?;
    let out = PyList::empty(py);
    for shot in obj.getattr("shots")?.try_iter()? {
        out.append(m.call_method1("asdict", (shot?,))?)?;
    }
    let kw = PyDict::new(py);
    kw.set_item("shots", out)?;
    Ok(kw.into_any())
}
pub fn shots(m: &Bound<'_, PyModule>) -> PyResult<()> {
    attrs(m, "dataclasses", &["dataclass", "asdict"])?;
    attrs(m, "typing", &["Optional", "Literal"])?;
    vocab(m, "shot_list")?;
    frozen_classes(m, include_str!("schema/shot_list.json"))?;
    m.add_function(wrap_pyfunction!(_shot_validation_errors, m)?)?;
    for (name, deco, f) in [
        ("__len__", "", wrap_pyfunction!(shot_len, m)?),
        ("__iter__", "", wrap_pyfunction!(shot_iter, m)?),
        ("shot_for_beat", "", wrap_pyfunction!(shot_for_beat, m)?),
        ("validate", "", wrap_pyfunction!(shot_validate, m)?),
        (
            "from_list",
            "classmethod",
            wrap_pyfunction!(shots_from_list, m)?,
        ),
        ("to_dict", "", wrap_pyfunction!(shots_to_dict, m)?),
    ] {
        put(m, "ShotList", name, deco, f)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn story_grammar_matches_published_contracts_and_envelope_consumers() {
        Python::attach(|py| -> PyResult<()> {
            let json = py.import("json")?;
            let sdk = py.import("hiob_contracts")?;
            let rows = json.call_method1(
                "loads",
                (include_str!("../tests/native/story-grammar.json"),),
            )?;
            let eq = |value: &Obj<'_>, want: &Obj<'_>| -> PyResult<bool> {
                json.call_method1("loads", (json.call_method1("dumps", (value,))?,))?
                    .eq(want)
            };
            for row in rows.try_iter()? {
                let row = row?.cast_into::<PyDict>()?;
                let field = |k: &str| row.as_any().get_item(k);
                if let Some(d) = row.get_item("schema_digest")? {
                    assert!(py
                        .import(ARES)?
                        .call_method0("ares_script_input_schema_digest")?
                        .eq(d)?);
                    continue;
                }
                let name = field("class")?.extract::<String>()?;
                let module = match name.as_str() {
                    "ShotList" => SHOTS,
                    "BeatPersonas" => PERSONAS,
                    "AresScriptInput" => ARES,
                    _ => SCRIPT,
                };
                let cls = py.import(module)?.getattr(&name)?;
                let raw = field("input")?;
                if name == "ShotList" || name == "BeatPersonas" {
                    let v = cls.call_method1("from_list", (&raw,))?;
                    assert!(v.call_method0("validate")?.eq(field("validation")?)?);
                    let persons = name == "BeatPersonas";
                    let out = v.call_method0(if persons { "to_list" } else { "to_dict" })?;
                    assert!(eq(&out, &field("value")?)?);
                    assert_eq!(v.len()?, v.try_iter()?.count());
                    for (i, item) in v.try_iter()?.enumerate() {
                        let item = item?;
                        let idx = item.getattr("beat_index")?;
                        assert!(v
                            .call_method1(
                                if persons { "by_beat" } else { "shot_for_beat" },
                                (&idx,)
                            )?
                            .getattr("beat_index")?
                            .eq(&idx)?);
                        if persons {
                            let expected = field("items")?.get_item(i)?;
                            assert!(item
                                .call_method0("normalized_render_mode")?
                                .eq(expected.get_item(1)?)?);
                            assert!(item.getattr("is_social_proof")?.eq(expected.get_item(2)?)?);
                        }
                    }
                    if persons && raw.is_truthy()? && v.call_method0("validate")?.len()? == 0 {
                        let result = sdk.call_method1("ensure_valid", ("BeatPersonas", &raw))?;
                        assert!(eq(&result.call_method0("to_list")?, &field("value")?)?);
                    }
                } else {
                    let v = cls.call_method1("from_dict", (raw,))?;
                    assert!(eq(
                        &py.import("dataclasses")?.call_method1("asdict", (&v,))?,
                        &field("value")?
                    )?);
                    for (k, want) in field("access")?.cast::<PyDict>()? {
                        let attr = v.getattr(k.extract::<String>()?)?;
                        let val = if attr.is_callable() {
                            attr.call0()?
                        } else {
                            attr
                        };
                        assert!(val.eq(want)?);
                    }
                }
            }
            let m = py.import(PERSONAS)?;
            for name in ["BeatPersona", "BeatPersonas"] {
                assert!(sdk.getattr(name)?.is(&m.getattr(name)?));
                assert!(sdk.call_method0("registered_contracts")?.contains(name)?);
            }
            for mode in ["still", "video", "avatar", "social_proof"] {
                assert!(m.getattr("RENDER_MODES")?.contains(mode)?);
            }
            let kw = PyDict::new(py);
            kw.set_item("beat_index", py.None())?;
            let bad = m.getattr("BeatPersona")?.call((), Some(&kw))?;
            let personas = m.getattr("BeatPersonas")?.call1(((bad,),))?;
            let validation = sdk.call_method1("validate_payload", ("BeatPersonas", personas))?;
            assert!(!validation.getattr("ok")?.is_truthy()?);
            assert!(validation
                .getattr("errors")?
                .to_string()
                .contains("beat_index"));
            Ok(())
        })
        .unwrap();
    }
}
