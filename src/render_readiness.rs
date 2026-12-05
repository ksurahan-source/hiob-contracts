use crate::classes::{frozen_classes, instance_method};
use pyo3::prelude::*;
use pyo3::types::{PyCFunction, PyDict, PyList, PySet, PyString, PyTuple};
type Obj<'p> = Bound<'p, PyAny>;
const BEAT: &str = "hiob_contracts.beat_plan";
const GATE: &str = "hiob_contracts.gate";
const TARGET: &str = "hiob_contracts.parzifal_target_input";
fn imports(m: &Bound<'_, PyModule>, module: &str, names: &[&str]) -> PyResult<()> {
    let src = m.py().import(module)?;
    for &key in names {
        m.add(key, src.getattr(key)?)?;
    }
    Ok(())
}
fn methods<'p>(
    m: &Bound<'p, PyModule>,
    class: &str,
    rules: &[(&str, bool, Bound<'p, PyCFunction>)],
) -> PyResult<()> {
    let cls = m.getattr(class)?;
    for (name, is_class, func) in rules {
        let method = instance_method(m, class, name, func.clone().into_any())?;
        cls.setattr(
            name,
            if *is_class {
                m.py()
                    .import("builtins")?
                    .call_method1("classmethod", (method,))?
            } else {
                method
            },
        )?;
    }
    Ok(())
}
fn get<'p>(v: &Obj<'p>, name: &str) -> PyResult<Obj<'p>> {
    v.call_method1("get", (name,))
}
fn string_or<'p>(v: Obj<'p>, fallback: &str) -> PyResult<Obj<'p>> {
    if v.is_truthy()? {
        Ok(v.str()?.into_any())
    } else {
        Ok(PyString::new(v.py(), fallback).into_any())
    }
}
fn first<'p>(v: &Obj<'p>, names: &[&str], last: Obj<'p>) -> PyResult<Obj<'p>> {
    for &name in names {
        let value = get(v, name)?;
        if value.is_truthy()? {
            return Ok(value);
        }
    }
    Ok(last)
}
#[pyfunction]
fn normalize_scene_direction<'p>(raw: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = raw.py();
    if !raw.is_instance_of::<PyDict>() {
        return Ok(py.None().into_bound(py));
    }
    let m = py.import(BEAT)?;
    let out = PyDict::new(py);
    for key in m.getattr("_SCENE_KEYS")?.try_iter()? {
        let key = key?;
        let v = string_or(raw.call_method1("get", (&key,))?, "")?.call_method0("strip")?;
        if v.is_truthy()? {
            let cap = m.getattr("_SCENE_CAPS")?.get_item(&key)?;
            let slice = py.import("builtins")?.call_method1("slice", (cap,))?;
            out.set_item(key, v.get_item(slice)?)?;
        }
    }
    Ok(if out.is_empty() {
        py.None().into_bound(py)
    } else {
        out.into_any()
    })
}
#[pyfunction]
fn beat_from_dict<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let m = py.import(BEAT)?;
    let explicit = get(d, "scene_direction")?;
    let dir = get(d, "direction")?;
    let scene = m.call_method1(
        "normalize_scene_direction",
        (if explicit.is_none() { &dir } else { &explicit },),
    )?;
    let shot = get(d, "shot_type")?;
    let kw = PyDict::new(py);
    kw.set_item("scene_direction", scene)?;
    kw.set_item(
        "shot_type",
        if shot.is_none() && !dir.is_instance_of::<PyDict>() {
            get(d, "shot")?
        } else {
            shot
        },
    )?;
    kw.set_item(
        "beat_index",
        py.import("builtins")?
            .call_method1("int", (d.get_item("beat_index")?,))?,
    )?;
    kw.set_item(
        "text",
        first(
            d,
            &["text", "line", "narration"],
            PyString::new(py, "").into_any(),
        )?,
    )?;
    kw.set_item(
        "emotion",
        first(d, &["emotion", "realm"], get(d, "six_realm")?)?,
    )?;
    kw.set_item("sfx_cue", first(d, &["sfx_cue"], get(d, "sfx")?)?)?;
    for key in [
        "voice_concept",
        "caption",
        "role",
        "duration_ms",
        "beat_duration_ms",
    ] {
        kw.set_item(key, get(d, key)?)?;
    }
    let cta = get(d, "cta")?;
    kw.set_item(
        "cta",
        if cta.is_instance_of::<PyDict>() {
            cta
        } else {
            py.None().into_bound(py)
        },
    )?;
    cls.call((), Some(&kw))
}
#[pyfunction]
fn beat_to_dict<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let d = py.import(BEAT)?.call_method1("asdict", (obj,))?;
    let scene = get(&d, "scene_direction")?;
    if scene.is_instance_of::<PyDict>() && scene.is_truthy()? {
        d.set_item("direction", py.get_type::<PyDict>().call1((scene,))?)?;
    }
    Ok(d)
}
#[pyfunction]
fn plan_validate(obj: &Obj<'_>) -> PyResult<Vec<&'static str>> {
    let py = obj.py();
    let idxs = PyList::empty(py);
    for beat in obj.getattr("beats")?.try_iter()? {
        idxs.append(beat?.getattr("beat_index")?)?;
    }
    let mut errs = Vec::new();
    let bi = py.import("builtins")?;
    if idxs.len() != bi.call_method1("set", (&idxs,))?.len()? {
        errs.push("beat_index 중복");
    }
    if !idxs.is_empty() {
        let sorted = bi.call_method1("sorted", (&idxs,))?;
        // A contiguous sorted integer sequence advances by one at each step.
        let start = bi.call_method1("min", (&idxs,))?;
        let stop = bi.call_method1("max", (&idxs,))?.add(1)?;
        let span = bi.call_method1("range", (start, stop))?;
        if span.len()? != sorted.len()? {
            errs.push("beat_index 연속성 깨짐(구멍)");
        } else {
            for (idx, expected) in sorted.try_iter()?.zip(span.try_iter()?) {
                if !idx?.eq(expected?)? {
                    errs.push("beat_index 연속성 깨짐(구멍)");
                    break;
                }
            }
        }
    }
    Ok(errs)
}
#[pyfunction]
fn beat_for<'p>(obj: &Obj<'p>, beat_index: &Obj<'p>) -> PyResult<Obj<'p>> {
    for b in obj.getattr("beats")?.try_iter()? {
        let b = b?;
        if b.getattr("beat_index")?.eq(beat_index)? {
            return Ok(b);
        }
    }
    Ok(obj.py().None().into_bound(obj.py()))
}
#[pyfunction(signature=(cls,beats,spine=None))]
fn from_list<'p>(cls: &Obj<'p>, beats: &Obj<'p>, spine: Option<&Obj<'p>>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let beat = py.import(BEAT)?.getattr("Beat")?;
    let mut out = Vec::new();
    if beats.is_truthy()? {
        for row in beats.try_iter()? {
            out.push(beat.call_method1("from_dict", (row?,))?);
        }
    }
    let kw = PyDict::new(py);
    kw.set_item("beats", PyTuple::new(py, out)?)?;
    kw.set_item("spine", spine)?;
    cls.call((), Some(&kw))
}
#[pyfunction]
fn plan_to_dict<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let beats = PyList::empty(py);
    for b in obj.getattr("beats")?.try_iter()? {
        beats.append(b?.call_method0("to_dict")?)?;
    }
    let out = PyDict::new(py);
    out.set_item("spine", obj.getattr("spine")?)?;
    out.set_item("beats", beats)?;
    Ok(out.into_any())
}
pub fn beat_plan(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    imports(m, "dataclasses", &["dataclass", "asdict"])?;
    imports(m, "typing", &["Any", "Optional"])?;
    let caps = PyDict::new(py);
    for (key, cap) in [
        ("shot", 300),
        ("subject", 500),
        ("setting", 300),
        ("overlay", 200),
    ] {
        caps.set_item(key, cap)?;
    }
    m.add("_SCENE_KEYS", py.get_type::<PyTuple>().call1((&caps,))?)?;
    m.add("_SCENE_CAPS", caps)?;
    m.add_function(wrap_pyfunction!(normalize_scene_direction, m)?)?;
    frozen_classes(m, include_str!("schema/beat_plan.json"))?;
    methods(
        m,
        "Beat",
        &[
            ("from_dict", true, wrap_pyfunction!(beat_from_dict, m)?),
            ("to_dict", false, wrap_pyfunction!(beat_to_dict, m)?),
        ],
    )?;
    methods(
        m,
        "BeatPlan",
        &[
            ("validate", false, wrap_pyfunction!(plan_validate, m)?),
            ("beat_for", false, wrap_pyfunction!(beat_for, m)?),
            ("from_list", true, wrap_pyfunction!(from_list, m)?),
            ("to_dict", false, wrap_pyfunction!(plan_to_dict, m)?),
        ],
    )
}
#[pyfunction]
fn target_validate(obj: &Obj<'_>) -> PyResult<Vec<&'static str>> {
    let mut errs = Vec::new();
    if !obj.getattr("brand_slug")?.is_truthy()? {
        errs.push("ParzifalTargetInput.brand_slug 필수");
    }
    for k in [
        "target_audience",
        "target_jtbd",
        "target_pain",
        "target_blocker",
        "voc_core_pain",
    ] {
        if obj.getattr(k)?.is_truthy()? {
            return Ok(errs);
        }
    }
    errs.push("ParzifalTargetInput: 최소 1개의 target fact 필요 (audience/jtbd/pain/blocker/voc_core_pain)");
    Ok(errs)
}
#[pyfunction]
fn target_to_dict<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.py().import(TARGET)?.call_method1("asdict", (obj,))
}
#[pyfunction]
fn target_from_dict<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let d = if d.is_truthy()? {
        d.clone()
    } else {
        PyDict::new(py).into_any()
    };
    let kw = PyDict::new(py);
    let base = py.import(TARGET)?.getattr("ParzifalTargetInput")?;
    for field in base.getattr("__dataclass_fields__")?.try_iter()? {
        let field = field?.extract::<String>()?;
        let v = match field.as_str() {
            "brand_slug" => string_or(get(&d, &field)?, "")?,
            "locale" => string_or(get(&d, &field)?, "ko")?,
            "voc_real_reviews" => d.call_method1("get", (&field, PyList::empty(py)))?,
            _ => get(&d, &field)?,
        };
        kw.set_item(field, v)?;
    }
    cls.call((), Some(&kw))
}
pub fn target(m: &Bound<'_, PyModule>) -> PyResult<()> {
    imports(m, "dataclasses", &["dataclass", "field", "asdict"])?;
    imports(m, "typing", &["Optional"])?;
    frozen_classes(m, include_str!("schema/parzifal_target_input.json"))?;
    methods(
        m,
        "ParzifalTargetInput",
        &[
            ("validate", false, wrap_pyfunction!(target_validate, m)?),
            ("from_dict", true, wrap_pyfunction!(target_from_dict, m)?),
            ("to_dict", false, wrap_pyfunction!(target_to_dict, m)?),
        ],
    )
}
fn missing<'p>(
    py: Python<'p>,
    all: &Bound<'p, PySet>,
    found: &Bound<'p, PySet>,
) -> PyResult<Obj<'p>> {
    py.import("builtins")?
        .call_method1("sorted", (all.call_method1("difference", (found,))?,))
}
#[pyfunction(signature=(plan,audio,media,*,require_voice_per_beat=Python::attach(|py| pyo3::types::PyBool::new(py,true).to_owned().into_any().unbind()),require_caption_per_beat=Python::attach(|py| pyo3::types::PyBool::new(py,true).to_owned().into_any().unbind())),text_signature="(plan, audio, media, *, require_voice_per_beat=True, require_caption_per_beat=True)") ]
fn assert_render_ready<'p>(
    plan: &Obj<'p>,
    audio: &Obj<'p>,
    media: &Obj<'p>,
    require_voice_per_beat: Py<PyAny>,
    require_caption_per_beat: Py<PyAny>,
) -> PyResult<Obj<'p>> {
    let py = plan.py();
    let gate = py.import(GATE)?.getattr("RenderReadiness")?;
    let all = PySet::empty(py)?;
    let voice = PySet::empty(py)?;
    let visuals = PySet::empty(py)?;
    let captions = PySet::empty(py)?;
    let mut violations = Vec::<String>::new();
    let mut warnings = Vec::<String>::new();
    for beat in plan.getattr("beats")?.try_iter()? {
        let beat = beat?;
        let idx = beat.getattr("beat_index")?;
        all.add(&idx)?;
        let cap = beat.getattr("caption")?;
        if cap.is_truthy()? && cap.call_method0("strip")?.is_truthy()? {
            captions.add(idx)?;
        }
    }
    if all.is_empty() {
        return gate.call1((false, ("BeatPlan에 비트 0개",)));
    }
    let mut has_music = false;
    for clip in audio.try_iter()? {
        let clip = clip?;
        let track = clip.getattr("track")?;
        let idx = clip.getattr("beat_index")?;
        if track.eq("voice")? && !idx.is_none() {
            voice.add(&idx)?;
        }
        has_music |= track.eq("music")?;
        for err in clip.call_method0("validate")?.try_iter()? {
            violations.push(format!("audio {track}@{idx}: {}", err?));
        }
    }
    for artifact in media.try_iter()? {
        let artifact = artifact?;
        let idx = artifact.getattr("beat_index")?;
        if !idx.is_none() {
            visuals.add(&idx)?;
        }
        for err in artifact.call_method0("validate")?.try_iter()? {
            violations.push(format!("media @{idx}: {}", err?));
        }
    }
    if require_voice_per_beat.bind(py).is_truthy()? {
        let ids = missing(py, &all, &voice)?;
        if ids.is_truthy()? {
            violations.push(format!("P1 보이스 없는 비트 {ids} (음소거 위험)"));
        }
    }
    let ids = missing(py, &all, &visuals)?;
    if ids.is_truthy()? {
        violations.push(format!("비주얼 없는 비트 {ids}"));
    }
    if require_caption_per_beat.bind(py).is_truthy()? {
        let ids = missing(py, &all, &captions)?;
        if ids.is_truthy()? {
            warnings.push(format!("P13 자막 없는 비트 {ids} (dead air 위험)"));
        }
    }
    if !has_music {
        violations.push("음악 트랙 없음".into());
    }
    gate.call1((
        violations.is_empty(),
        PyTuple::new(py, violations)?,
        PyTuple::new(py, warnings)?,
    ))
}
pub fn gate(m: &Bound<'_, PyModule>) -> PyResult<()> {
    imports(m, "dataclasses", &["dataclass", "field"])?;
    imports(m, BEAT, &["BeatPlan"])?;
    imports(m, "hiob_contracts.audio_clip", &["AudioClip"])?;
    imports(m, "hiob_contracts.media_artifact", &["MediaArtifact"])?;
    frozen_classes(m, include_str!("schema/gate.json"))?;
    m.add_function(wrap_pyfunction!(assert_render_ready, m)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn beat_direction_aliases_and_target_inputs_match_historical_callers() {
        Python::attach(|py| -> PyResult<()> {
            let rows = py
                .import("json")?
                .call_method1("loads", (include_str!("../tests/native/beat-target.json"),))?;
            for row in rows.try_iter()? {
                let row = row?;
                let input = row.get_item("input")?;
                let value = if row.get_item("type")?.eq("beat")? {
                    let plan = py.import(BEAT)?.getattr("BeatPlan")?;
                    let v = plan.call_method1("from_list", (input, "spine"))?;
                    let encoded = v.call_method0("to_dict")?;
                    let again =
                        plan.call_method1("from_list", (encoded.get_item("beats")?, "spine"))?;
                    for b in v.getattr("beats")?.try_iter()? {
                        let b = b?;
                        let index = b.getattr("beat_index")?;
                        assert!(v
                            .call_method1("beat_for", (&index,))?
                            .eq(again.call_method1("beat_for", (index,))?)?);
                    }
                    v
                } else {
                    py.import(TARGET)?
                        .getattr("ParzifalTargetInput")?
                        .call_method1("from_dict", (input,))?
                };
                assert!(value.call_method0("to_dict")?.eq(row.get_item("output")?)?);
                assert!(value
                    .call_method0("validate")?
                    .eq(row.get_item("validation")?)?);
            }
            Ok(())
        })
        .unwrap();
    }
    #[test]
    fn final_render_requires_a_playable_music_track() {
        Python::attach(|py| -> PyResult<()> {
            let gate = py.import(GATE)?;
            let beat = PyDict::new(py);
            beat.set_item("beat_index", 0)?;
            beat.set_item("caption", "caption")?;
            let plan = gate
                .getattr("BeatPlan")?
                .call_method1("from_list", ([beat],))?;
            let kwargs = PyDict::new(py);
            kwargs.set_item("track", "voice")?;
            kwargs.set_item("beat_index", 0)?;
            kwargs.set_item("storage_key", "voice.wav")?;
            let voice = gate.getattr("AudioClip")?.call((), Some(&kwargs))?;
            let media = PyDict::new(py);
            media.set_item("kind", "still")?;
            media.set_item("beat_index", 0)?;
            media.set_item("storage_key", "image.png")?;
            let image = gate.getattr("MediaArtifact")?.call((), Some(&media))?;
            let check = |audio| {
                gate.call_method1("assert_render_ready", (&plan, audio, [image.clone()]))
            };
            let missing = check(vec![voice.clone()])?;
            assert!(!missing.getattr("ok")?.is_truthy()?);
            assert!(missing.getattr("violations")?.contains("음악 트랙 없음")?);
            kwargs.set_item("track", "music")?;
            kwargs.set_item("beat_index", py.None())?;
            kwargs.del_item("storage_key")?;
            let unbound = gate.getattr("AudioClip")?.call((), Some(&kwargs))?;
            assert!(!check(vec![voice.clone(), unbound])?
                .getattr("ok")?
                .is_truthy()?);
            kwargs.set_item("storage_key", "music.wav")?;
            let music = gate.getattr("AudioClip")?.call((), Some(&kwargs))?;
            assert!(check(vec![voice, music])?.getattr("ok")?.is_truthy()?);
            Ok(())
        })
        .unwrap();
    }
}
