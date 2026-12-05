use crate::classes::{frozen_classes, instance_method, literal};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyModule};

type Obj<'p> = Bound<'p, PyAny>;
fn get<'p>(d: &Obj<'p>, k: &str) -> PyResult<Obj<'p>> {
    d.call_method1("get", (k,))
}
fn fallback<'p>(v: Obj<'p>, default: impl IntoPyObjectExt<'p>) -> PyResult<Obj<'p>> {
    if v.is_truthy()? {
        Ok(v)
    } else {
        default.into_bound_py_any(v.py())
    }
}
use pyo3::IntoPyObjectExt;
fn dictionary<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    fallback(v.clone(), PyDict::new(v.py()))
}
fn copy_fields<'p>(kw: &Bound<'p, PyDict>, d: &Obj<'p>, names: &[&str]) -> PyResult<()> {
    for &key in names {
        kw.set_item(key, get(d, key)?)?;
    }
    Ok(())
}
fn member(v: &Obj<'_>, options: &[&str]) -> PyResult<bool> {
    for &option in options {
        if v.eq(option)? {
            return Ok(true);
        }
    }
    Ok(false)
}
fn location(o: &Obj<'_>) -> PyResult<bool> {
    Ok(o.getattr("url")?.is_truthy()? || o.getattr("storage_key")?.is_truthy()?)
}

#[pyfunction]
fn to_dict<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.py()
        .import("dataclasses")?
        .call_method1("asdict", (obj,))
}

#[pyfunction]
fn heroine_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut errs = vec![];
    for (key, allowed, msg) in [
        (
            "brief_protagonist",
            &["여"][..],
            "non-female protagonist 시도 (Heroine은 여성만)",
        ),
        (
            "visual_archetype",
            &["everywoman", "mentor", "witness"],
            "미지원 archetype",
        ),
        (
            "voice_concept",
            &["female1", "female2"],
            "미지원 voice_concept",
        ),
        (
            "visual_style",
            &["photoreal", "cute_illustration"],
            "미지원 visual_style",
        ),
        ("locale", &["ko", "en"], "미지원 locale"),
    ] {
        let v = obj.getattr(key)?;
        if !member(&v, allowed)? {
            errs.push(format!("{msg}: {v}"));
        }
    }
    Ok(errs)
}
#[pyfunction]
fn heroine_from_dict<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(cls.py());
    for (key, default) in [
        ("brief_protagonist", "여"),
        ("visual_archetype", "everywoman"),
        ("voice_concept", "female1"),
        ("visual_style", "photoreal"),
        ("locale", "ko"),
    ] {
        kw.set_item(key, fallback(get(d, key)?, default)?)?;
    }
    copy_fields(&kw, d, &["age_range", "name"])?;
    cls.call((), Some(&kw))
}

#[pyfunction]
fn kling_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut errs = vec![];
    if obj.getattr("beat_index")?.is_none() {
        errs.push("beat_index 없음 (비트 결박 필수)".into());
    }
    let line = obj.getattr("script_line")?;
    if !line.is_truthy()? || !line.call_method0("strip")?.is_truthy()? {
        errs.push("script_line 빈 문자열 (발화 필수)".into());
    }
    let style = obj.getattr("style")?;
    if !member(&style, &["photoreal", "cute_illustration"])? {
        errs.push(format!("style 미지원: {style}"));
    }
    if !location(obj)? {
        errs.push("url/storage_key 둘 다 없음 (재생 불가)".into());
    }
    let cf = obj.getattr("lip_sync_confidence")?;
    if !cf.is_none() && !(cf.ge(0)? && cf.le(1)?) {
        errs.push(format!("lip_sync_confidence 범위 오류: {cf}"));
    }
    Ok(errs)
}
#[pyfunction]
fn kling_from_dict<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let kw = PyDict::new(py);
    kw.set_item(
        "beat_index",
        py.import("builtins")?
            .call_method1("int", (d.get_item("beat_index")?,))?,
    )?;
    kw.set_item("style", fallback(get(d, "style")?, "photoreal")?)?;
    kw.set_item("script_line", fallback(get(d, "script_line")?, "")?)?;
    let emotion = get(d, "emotion")?;
    kw.set_item(
        "emotion",
        if emotion.is_truthy()? {
            emotion
        } else {
            get(d, "realm")?
        },
    )?;
    copy_fields(
        &kw,
        d,
        &["duration_ms", "url", "storage_key", "lip_sync_confidence"],
    )?;
    cls.call((), Some(&kw))
}

#[pyfunction]
fn audio_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut errs = vec![];
    let track = obj.getattr("track")?;
    if !member(&track, &["voice", "sfx", "music"])? {
        errs.push(format!("track 미지원: {track}"));
    }
    if member(&track, &["voice", "sfx"])? && obj.getattr("beat_index")?.is_none() {
        errs.push(format!("{track} 클립에 beat_index 없음 (P1 침묵 위험)"));
    }
    if !location(obj)? {
        errs.push("url/storage_key 둘 다 없음 (재생 불가)".into());
    }
    let bpm = obj.getattr("bpm")?;
    if !bpm.is_none() && bpm.le(0)? {
        errs.push(format!("bpm must be > 0 when set (got {bpm})"));
    }
    Ok(errs)
}
fn mapped_track<'p>(py: Python<'p>, track: &Obj<'p>) -> PyResult<Obj<'p>> {
    py.import("hiob_contracts.audio_clip")?
        .getattr("_TRACK_ALIASES")?
        .call_method1("get", (track, track))
}
fn list_or_none<'p>(v: Obj<'p>) -> PyResult<Obj<'p>> {
    if v.is_none() {
        Ok(v)
    } else {
        v.py().get_type::<PyList>().call1((v,))
    }
}
#[pyfunction]
fn audio_from_dict<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = dictionary(d)?;
    let py = cls.py();
    let kw = PyDict::new(py);
    kw.set_item(
        "track",
        mapped_track(py, &d.call_method1("get", ("track", ""))?)?,
    )?;
    copy_fields(
        &kw,
        &d,
        &[
            "beat_index",
            "url",
            "storage_key",
            "duration_ms",
            "voice_concept",
            "affinity",
            "bpm",
        ],
    )?;
    kw.set_item("beat_markers", list_or_none(get(&d, "beat_markers")?)?)?;
    cls.call((), Some(&kw))
}
#[pyfunction(signature=(cls,slot,artifact))]
fn audio_from_slot<'p>(cls: &Obj<'p>, slot: &Obj<'p>, artifact: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let kw = PyDict::new(py);
    let artifact = dictionary(artifact)?;
    let attrs = dictionary(&get(&artifact, "attributes")?)?;
    kw.set_item(
        "track",
        mapped_track(py, &slot.call_method1("get", ("track", ""))?)?,
    )?;
    copy_fields(&kw, slot, &["beat_index"])?;
    copy_fields(&kw, &artifact, &["url", "storage_key", "duration_ms"])?;
    copy_fields(&kw, &attrs, &["voice_concept", "affinity"])?;
    kw.set_item(
        "bpm",
        artifact.call_method1("get", ("bpm", get(&attrs, "bpm")?))?,
    )?;
    kw.set_item(
        "beat_markers",
        list_or_none(
            artifact.call_method1("get", ("beat_markers", get(&attrs, "beat_markers")?))?,
        )?,
    )?;
    cls.call((), Some(&kw))
}

#[pyfunction]
fn media_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut errs = vec![];
    let kind = obj.getattr("kind")?;
    if !member(&kind, &["still", "video", "avatar", "carousel"])? {
        errs.push(format!("kind 미지원: {kind}"));
    }
    if obj.getattr("beat_index")?.is_none() {
        errs.push("beat_index 없음".into());
    }
    if !location(obj)? {
        errs.push("url/storage_key 없음".into());
    }
    Ok(errs)
}
#[pyfunction]
fn media_from_dict<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = dictionary(d)?;
    let py = cls.py();
    let kw = PyDict::new(py);
    kw.set_item("kind", fallback(get(&d, "kind")?, "still")?)?;
    let beat = get(&d, "beat_index")?;
    if beat.is_none() {
        kw.set_item("beat_index", 0)?;
    } else {
        kw.set_item(
            "beat_index",
            py.import("builtins")?
                .call_method1("int", (d.get_item("beat_index")?,))?,
        )?;
    }
    copy_fields(
        &kw,
        &d,
        &[
            "url",
            "storage_key",
            "duration_ms",
            "width",
            "height",
            "mime",
            "style",
        ],
    )?;
    cls.call((), Some(&kw))
}
#[pyfunction(signature=(cls,slot,artifact))]
fn media_from_slot<'p>(cls: &Obj<'p>, slot: &Obj<'p>, artifact: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let kw = PyDict::new(py);
    let artifact = dictionary(artifact)?;
    let attrs = dictionary(&get(&artifact, "attributes")?)?;
    let mime = fallback(get(&artifact, "mime")?, "")?;
    let kind = if mime.call_method1("startswith", ("video",))?.is_truthy()? {
        "video"
    } else {
        "still"
    };
    kw.set_item("kind", fallback(get(&attrs, "kind")?, kind)?)?;
    kw.set_item("mime", fallback(mime, py.None())?)?;
    copy_fields(&kw, slot, &["beat_index"])?;
    copy_fields(
        &kw,
        &artifact,
        &["url", "storage_key", "duration_ms", "width", "height"],
    )?;
    let style = get(&attrs, "style")?;
    kw.set_item(
        "style",
        if style.is_truthy()? {
            style
        } else {
            get(&attrs, "persona_visual_style")?
        },
    )?;
    cls.call((), Some(&kw))
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let name = m.name()?.to_string();
    let short = name.rsplit('.').next().unwrap_or(&name);
    let (class, schema, valid, read, slot, alias, values): (_, _, _, _, _, _, &[&str]) = match short
    {
        "audio_clip" => (
            "AudioClip",
            include_str!("schema/audio_clip.json"),
            wrap_pyfunction!(audio_validate, m)?,
            wrap_pyfunction!(audio_from_dict, m)?,
            Some(wrap_pyfunction!(audio_from_slot, m)?),
            Some("Track"),
            &["voice", "sfx", "music"],
        ),
        "media_artifact" => (
            "MediaArtifact",
            include_str!("schema/media_artifact.json"),
            wrap_pyfunction!(media_validate, m)?,
            wrap_pyfunction!(media_from_dict, m)?,
            Some(wrap_pyfunction!(media_from_slot, m)?),
            Some("MediaKind"),
            &["still", "video", "avatar", "carousel"],
        ),
        "heroine" => (
            "Heroine",
            include_str!("schema/heroine.json"),
            wrap_pyfunction!(heroine_validate, m)?,
            wrap_pyfunction!(heroine_from_dict, m)?,
            None,
            Some("HeroineArchetype"),
            &["everywoman", "mentor", "witness"],
        ),
        _ => (
            "KlingVideo",
            include_str!("schema/klingvideo.json"),
            wrap_pyfunction!(kling_validate, m)?,
            wrap_pyfunction!(kling_from_dict, m)?,
            None,
            None,
            &[],
        ),
    };
    let typing = py.import("typing")?;
    for n in ["Optional", "Literal"] {
        m.add(n, typing.getattr(n)?)?;
    }
    let dc = py.import("dataclasses")?;
    for n in ["dataclass", "asdict"] {
        m.add(n, dc.getattr(n)?)?;
    }
    if let Some(a) = alias {
        m.add(a, literal(py, values)?)?;
    }
    if short == "audio_clip" {
        let aliases = PyDict::new(py);
        for k in values {
            aliases.set_item(*k, *k)?;
        }
        aliases.set_item("voiceover", "voice")?;
        m.add("_TRACK_ALIASES", aliases)?;
    }
    frozen_classes(m, schema)?;
    let c = m.getattr(class)?;
    for (name, f, classmethod) in [
        ("validate", valid, false),
        ("from_dict", read, true),
        ("to_dict", wrap_pyfunction!(to_dict, m)?, false),
    ] {
        let method = instance_method(m, class, name, f.into_any())?;
        c.setattr(
            name,
            if classmethod {
                py.import("builtins")?
                    .call_method1("classmethod", (method,))?
            } else {
                method
            },
        )?;
    }
    if let Some(f) = slot {
        let method = instance_method(m, class, "from_slot_artifact", f.into_any())?;
        c.setattr(
            "from_slot_artifact",
            py.import("builtins")?
                .call_method1("classmethod", (method,))?,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pyo3::types::PyTuple;

    #[test]
    fn compare_media_contracts_to_existing_receipts() {
        Python::attach(|py| -> PyResult<()> {
            let fixtures = py
                .import("json")?
                .call_method1("loads", (include_str!("../tests/native/media.json"),))?;
            for row in fixtures.try_iter()? {
                let row = row?.cast_into::<PyDict>()?;
                let at = |k: &str| row.as_any().get_item(k);
                let m = py.import(format!("hiob_contracts.{}", at("module")?))?;
                let c = m.getattr(at("class")?.extract::<String>()?)?;
                let args =
                    PyTuple::new(py, at("args")?.try_iter()?.collect::<PyResult<Vec<_>>>()?)?;
                let result = c.call_method1(at("method")?.extract::<String>()?, args);
                if let Some(error) = row.get_item("error")? {
                    assert!(
                        result
                            .unwrap_err()
                            .get_type(py)
                            .name()?
                            .as_any()
                            .eq(error)?,
                        "{row}"
                    );
                    continue;
                }
                let value = result?;
                assert!(value.call_method0("to_dict")?.eq(at("output")?)?, "{row}");
                let validation = value.call_method0("validate");
                if let Some(error) = row.get_item("validate_error")? {
                    assert!(
                        validation
                            .unwrap_err()
                            .get_type(py)
                            .name()?
                            .as_any()
                            .eq(error)?,
                        "{row}"
                    );
                } else {
                    assert!(validation?.eq(at("messages")?)?, "{row}");
                }
            }
            Ok(())
        })
        .unwrap();
    }
}
