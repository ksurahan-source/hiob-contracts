use crate::classes::{frozen_classes, instance_method};
use pyo3::{
    prelude::*,
    types::{PyBool, PyCFunction, PyDict, PyInt, PyList, PyString, PyTuple},
};
type Obj<'p> = Bound<'p, PyAny>;
const NAME: &str = "hiob_contracts.planet_envelopes";
fn mapping<'p>(d: &Obj<'p>) -> PyResult<Obj<'p>> {
    Ok(if d.is_truthy()? {
        d.clone()
    } else {
        PyDict::new(d.py()).into_any()
    })
}
fn get<'p>(d: &Obj<'p>, key: &str) -> PyResult<Obj<'p>> {
    d.call_method1("get", (key,))
}
fn or_fields<'p>(d: &Obj<'p>, keys: &[&str]) -> PyResult<Obj<'p>> {
    let mut v = d.py().None().into_bound(d.py());
    for key in keys {
        v = get(d, key)?;
        if v.is_truthy()? {
            break;
        }
    }
    Ok(v)
}
fn text<'p>(d: &Obj<'p>, keys: &[&str], default: &str) -> PyResult<Bound<'p, PyString>> {
    let v = or_fields(d, keys)?;
    if v.is_truthy()? {
        v.str()
    } else {
        Ok(PyString::new(d.py(), default))
    }
}
fn int<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    v.py().get_type::<PyInt>().call1((v,))
}
fn integer_or_zero<'p>(d: &Obj<'p>, key: &str) -> PyResult<Obj<'p>> {
    let v = get(d, key)?;
    if v.is_truthy()? {
        int(&v)
    } else {
        Ok(0u8.into_pyobject(d.py())?.into_any())
    }
}
fn sequence(v: &Obj<'_>) -> bool {
    v.is_instance_of::<PyList>() || v.is_instance_of::<PyTuple>()
}
fn seq_or_empty<'p>(d: &Obj<'p>, key: &str) -> PyResult<Obj<'p>> {
    let v = get(d, key)?;
    if sequence(&v) {
        d.py().get_type::<PyTuple>().call1((v,))
    } else {
        Ok(PyTuple::empty(d.py()).into_any())
    }
}
fn dict_val<'p>(d: &Obj<'p>, key: &str) -> PyResult<Obj<'p>> {
    let v = mapping(&get(d, key)?)?;
    d.py().get_type::<PyDict>().call1((v,))
}
fn set_texts(d: &Obj<'_>, kw: &Bound<'_, PyDict>, fields: &[&str]) -> PyResult<()> {
    for f in fields {
        kw.set_item(f, text(d, &[f], "")?)?;
    }
    Ok(())
}
#[pyfunction]
fn _visual_beat_plan<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    let t = py.import(NAME)?.getattr("BeatPlan")?;
    if value.is_instance(&t)? {
        return Ok(value.clone());
    }
    if value.is_instance_of::<PyList>() {
        return t.call_method1("from_list", (value,));
    }
    let mut beats = PyList::empty(py).into_any();
    let kw = PyDict::new(py);
    if value.is_instance_of::<PyDict>() {
        let raw = get(value, "beats")?;
        if raw.is_truthy()? {
            beats = raw;
        }
        kw.set_item("spine", get(value, "spine")?)?;
    }
    t.call_method("from_list", (beats,), Some(&kw))
}
#[pyfunction]
fn _visual_context<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let t = value.py().import(NAME)?.getattr("VisualContext")?;
    if value.is_instance(&t)? {
        Ok(value.clone())
    } else if value.is_instance_of::<PyDict>() {
        t.call_method1("from_dict", (value,))
    } else {
        t.call_method1("from_dict", (PyDict::new(value.py()),))
    }
}
#[pyfunction]
fn _visual_beat_personas<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let t = value.py().import(NAME)?.getattr("BeatPersonas")?;
    if value.is_instance(&t)? {
        return Ok(value.clone());
    }
    if value.is_instance_of::<PyList>() {
        return t.call_method1("from_list", (value,));
    }
    if value.is_instance_of::<PyDict>() && value.contains("items")? {
        let v = get(value, "items")?;
        if v.is_truthy()? {
            return t.call_method1("from_list", (v,));
        }
        return t.call_method1("from_list", (PyList::empty(value.py()),));
    }
    t.call0()
}
#[pyfunction]
fn context_from<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = mapping(d)?;
    let kw = PyDict::new(cls.py());
    set_texts(
        &d,
        &kw,
        &[
            "visual_style",
            "ethnicity",
            "listing_environment_lock",
            "vertical_style_lock",
            "axis_gaze_lock",
        ],
    )?;
    kw.set_item("product_present", get(&d, "product_present")?.is_truthy()?)?;
    cls.call((), Some(&kw))
}
#[pyfunction]
fn visual_from<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = mapping(d)?;
    let kw = PyDict::new(cls.py());
    kw.set_item("beat_plan", _visual_beat_plan(&get(&d, "beat_plan")?)?)?;
    kw.set_item("context", _visual_context(&get(&d, "context")?)?)?;
    kw.set_item(
        "beat_personas",
        _visual_beat_personas(&get(&d, "beat_personas")?)?,
    )?;
    kw.set_item("element_locks", dict_val(&d, "element_locks")?)?;
    cls.call((), Some(&kw))
}
#[pyfunction]
fn audio_from<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = mapping(d)?;
    let kw = PyDict::new(cls.py());
    set_texts(
        &d,
        &kw,
        &[
            "voice_persona",
            "voice_concept",
            "source_text",
            "music_vibe",
        ],
    )?;
    let beat = get(&d, "beat_index")?;
    kw.set_item(
        "beat_index",
        if beat.is_none() { beat } else { int(&beat)? },
    )?;
    kw.set_item("music_bpm", integer_or_zero(&d, "music_bpm")?)?;
    kw.set_item("music_pool", seq_or_empty(&d, "music_pool")?)?;
    kw.set_item("target_ms", integer_or_zero(&d, "target_ms")?)?;
    cls.call((), Some(&kw))
}
#[pyfunction]
fn sfx_from<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = mapping(d)?;
    let kw = PyDict::new(cls.py());
    for f in ["cues", "asset_pool"] {
        kw.set_item(f, seq_or_empty(&d, f)?)?;
    }
    set_texts(&d, &kw, &["shot_list_digest"])?;
    cls.call((), Some(&kw))
}
#[pyfunction]
fn render_from<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = mapping(d)?;
    let kw = PyDict::new(cls.py());
    kw.set_item(
        "render_job_id",
        text(&d, &["render_job_id", "renderJobId"], "")?,
    )?;
    kw.set_item("run_id", text(&d, &["run_id", "runId"], "")?)?;
    kw.set_item("composition", text(&d, &["composition"], "timelineV2")?)?;
    kw.set_item("mode", text(&d, &["mode"], "final")?)?;
    kw.set_item(
        "approved_final_render",
        d.call_method1(
            "get",
            ("approved_final_render", get(&d, "approvedFinalRender")?),
        )?
        .is_truthy()?,
    )?;
    kw.set_item("modifications", dict_val(&d, "modifications")?)?;
    cls.call((), Some(&kw))
}
#[pyfunction]
fn response_from<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = mapping(d)?;
    let kw = PyDict::new(cls.py());
    set_texts(&d, &kw, &["render_job_id", "snapshot_id", "render_status"])?;
    for f in ["output_url", "duration_s", "error"] {
        kw.set_item(f, get(&d, f)?)?;
    }
    cls.call((), Some(&kw))
}
#[pyfunction]
fn insights_from<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = mapping(d)?;
    let kw = PyDict::new(cls.py());
    kw.set_item("raw_insights", seq_or_empty(&d, "raw_insights")?)?;
    kw.set_item("run_brand_map", dict_val(&d, "run_brand_map")?)?;
    let wd = get(&d, "window_days")?;
    if !wd.is_none() {
        kw.set_item("window_days", int(&wd)?)?;
    } else {
        kw.set_item("window_days", 30)?;
    }
    cls.call((), Some(&kw))
}
#[pyfunction]
fn from_render_result<'p>(
    cls: &Obj<'p>,
    render_job_id: &Obj<'p>,
    result: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let d = mapping(result)?;
    let success = get(&d, "success")?;
    let url = or_fields(&d, &["output_url", "outputUrl"])?;
    let status = text(&d, &["status"], "")?;
    let explicit_failure = success.is_instance_of::<PyBool>() && !success.is_truthy()?;
    let terminal_failure = status == "failed" || status == "cancelled" || status == "canceled";
    let ok = !explicit_failure && !terminal_failure && (success.is_truthy()? || url.is_truthy()?);
    let status = if !status.is_truthy()? || (explicit_failure && status == "completed") {
        PyString::new(cls.py(), if ok { "completed" } else { "failed" })
    } else {
        status
    };

    let kw = PyDict::new(cls.py());
    kw.set_item("render_job_id", render_job_id)?;
    kw.set_item("snapshot_id", text(&d, &["snapshotId", "snapshot_id"], "")?)?;
    kw.set_item("render_status", status)?;
    kw.set_item("output_url", url)?;
    let duration = get(&d, "duration_s")?;
    kw.set_item(
        "duration_s",
        if duration.is_none() {
            get(&d, "durationS")?
        } else {
            duration
        },
    )?;
    if !ok && get(&d, "error")?.is_truthy()? {
        let e = PyDict::new(cls.py());
        e.set_item("reason", get(&d, "error")?)?;
        kw.set_item("error", e)?;
    } else {
        kw.set_item("error", cls.py().None())?;
    }
    cls.call((), Some(&kw))
}
#[pyfunction]
fn dispatch<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    let py = obj.py();
    let d = PyDict::new(py);
    for (k, f) in [
        ("renderJobId", "render_job_id"),
        ("runId", "run_id"),
        ("composition", "composition"),
        ("mode", "mode"),
    ] {
        d.set_item(k, obj.getattr(f)?)?;
    }
    let flag = obj.getattr("approved_final_render")?.is_truthy()?;
    d.set_item("approvedFinalRender", flag)?;
    d.set_item(
        "modifications",
        py.get_type::<PyDict>()
            .call1((obj.getattr("modifications")?,))?,
    )?;
    d.set_item("gated", obj.getattr("mode")?.eq("final")? && !flag)?;
    Ok(d)
}
#[pyfunction]
fn context_validate(_obj: &Obj<'_>) -> Vec<String> {
    Vec::new()
}
#[pyfunction]
fn visual_validate<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyList>> {
    let errs = PyList::empty(obj.py());
    let plan = obj.getattr("beat_plan")?;
    if plan.is_none() {
        errs.append("VisualRequest.beat_plan 필수")?;
    } else if plan.hasattr("validate")? {
        let e = plan.call_method0("validate")?;
        if e.is_truthy()? {
            errs.call_method1("extend", (e,))?;
        }
    }
    Ok(errs)
}
#[pyfunction]
fn audio_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let music = obj.getattr("music_vibe")?.is_truthy()?
        || obj.getattr("target_ms")?.gt(0)?
        || obj.getattr("music_pool")?.is_truthy()?;
    let voice = obj.getattr("voice_persona")?.is_truthy()?
        || obj.getattr("voice_concept")?.is_truthy()?
        || obj.getattr("source_text")?.is_truthy()?;
    Ok(if music || voice {
        vec![]
    } else {
        vec!["AudioRequest: voice 또는 music 필드 최소 1개 필요".into()]
    })
}
#[pyfunction]
fn sfx_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let cues = obj.getattr("cues")?;
    if !sequence(&cues) {
        return Ok(vec!["SFXRequest.cues must be a list/tuple".into()]);
    }
    let mut msgs = Vec::new();
    for (i, cue) in cues.try_iter()?.enumerate() {
        let cue = cue?;
        if !cue.is_instance_of::<PyDict>() {
            msgs.push(format!("SFXRequest.cues[{i}] must be a dict"));
        } else if get(&cue, "beat_index")?.is_none()
            && !or_fields(&cue, &["text", "cue"])?.is_truthy()?
        {
            msgs.push(format!(
                "SFXRequest.cues[{i}]: beat_index 또는 text/cue 필요"
            ));
        }
    }
    Ok(msgs)
}
#[pyfunction]
fn render_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut msgs = Vec::new();
    for f in ["render_job_id", "run_id"] {
        if !obj.getattr(f)?.is_truthy()? {
            msgs.push(format!("RenderJobRequest.{f} 필수"));
        }
    }
    if obj.getattr("mode")?.eq("final")? && !obj.getattr("approved_final_render")?.is_truthy()? {
        msgs.push("RenderJobRequest: mode=final 이면 approved_final_render 필수".into());
    }
    Ok(msgs)
}
#[pyfunction]
fn response_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut msgs = Vec::new();
    if !obj.getattr("render_job_id")?.is_truthy()? {
        msgs.push("RenderJobResponse.render_job_id 필수".into());
    }
    if obj.getattr("render_status")?.eq("completed")? && !obj.getattr("output_url")?.is_truthy()? {
        msgs.push("RenderJobResponse: completed인데 output_url 없음".into());
    }
    Ok(msgs)
}
#[pyfunction]
fn insights_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut msgs = Vec::new();
    if obj.getattr("window_days")?.le(0)? {
        msgs.push("ProcessInsightsRequest.window_days must be > 0".into());
    }
    if !sequence(&obj.getattr("raw_insights")?) {
        msgs.push("ProcessInsightsRequest.raw_insights must be a list/tuple".into());
    }
    if !obj.getattr("run_brand_map")?.is_instance_of::<PyDict>() {
        msgs.push("ProcessInsightsRequest.run_brand_map must be a dict".into());
    }
    Ok(msgs)
}
fn to_dict<'p>(obj: &Obj<'p>, fields: &[&str]) -> PyResult<Bound<'p, PyDict>> {
    let py = obj.py();
    let d = PyDict::new(py);
    for &f in fields {
        let raw = obj.getattr(f)?;
        let v = match f {
            "asset_pool" | "cues" | "music_pool" | "raw_insights" => {
                py.get_type::<PyList>().call1((raw,))?
            }
            "modifications" | "run_brand_map" => py.get_type::<PyDict>().call1((raw,))?,
            _ => raw,
        };
        d.set_item(f, v)?;
    }
    Ok(d)
}
fn bind(
    m: &Bound<'_, PyModule>,
    class: &str,
    name: &str,
    f: Bound<'_, PyCFunction>,
    class_method: bool,
) -> PyResult<()> {
    let method = instance_method(m, class, name, f.into_any())?;
    let method = if class_method {
        m.py()
            .import("builtins")?
            .call_method1("classmethod", (method,))?
    } else {
        method
    };
    m.getattr(class)?.setattr(name, method)
}
#[pyfunction]
fn context_dict<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    to_dict(
        obj,
        &[
            "visual_style",
            "ethnicity",
            "listing_environment_lock",
            "vertical_style_lock",
            "axis_gaze_lock",
            "product_present",
        ],
    )
}
#[pyfunction]
fn audio_dict<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    to_dict(
        obj,
        &[
            "voice_persona",
            "voice_concept",
            "source_text",
            "beat_index",
            "music_vibe",
            "music_bpm",
            "music_pool",
            "target_ms",
        ],
    )
}
#[pyfunction]
fn sfx_dict<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    to_dict(obj, &["cues", "asset_pool", "shot_list_digest"])
}
#[pyfunction]
fn render_dict<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    to_dict(
        obj,
        &[
            "render_job_id",
            "run_id",
            "composition",
            "mode",
            "approved_final_render",
            "modifications",
        ],
    )
}
#[pyfunction]
fn response_dict<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    to_dict(
        obj,
        &[
            "render_job_id",
            "snapshot_id",
            "render_status",
            "output_url",
            "duration_s",
            "error",
        ],
    )
}
#[pyfunction]
fn insights_dict<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    to_dict(obj, &["raw_insights", "run_brand_map", "window_days"])
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    m.add("dataclass", py.import("dataclasses")?.getattr("dataclass")?)?;
    m.add("field", py.import("dataclasses")?.getattr("field")?)?;
    m.add(
        "BeatPlan",
        py.import("hiob_contracts.beat_plan")?.getattr("BeatPlan")?,
    )?;
    m.add(
        "MediaArtifact",
        py.import("hiob_contracts.media_artifact")?
            .getattr("MediaArtifact")?,
    )?;
    m.add(
        "AudioClip",
        py.import("hiob_contracts.audio_clip")?
            .getattr("AudioClip")?,
    )?;
    m.add(
        "BeatPersonas",
        py.import("hiob_contracts.beat_personas")?
            .getattr("BeatPersonas")?,
    )?;
    m.add(
        "BeatPersona",
        py.import("hiob_contracts.beat_personas")?
            .getattr("BeatPersona")?,
    )?;
    frozen_classes(m, include_str!("schema/planet_envelopes.json"))?;
    m.add_function(wrap_pyfunction!(_visual_beat_plan, m)?)?;
    m.add_function(wrap_pyfunction!(_visual_context, m)?)?;
    m.add_function(wrap_pyfunction!(_visual_beat_personas, m)?)?;
    bind(
        m,
        "VisualContext",
        "validate",
        wrap_pyfunction!(context_validate, m)?,
        false,
    )?;
    bind(
        m,
        "VisualContext",
        "to_dict",
        wrap_pyfunction!(context_dict, m)?,
        false,
    )?;
    bind(
        m,
        "VisualContext",
        "from_dict",
        wrap_pyfunction!(context_from, m)?,
        true,
    )?;
    bind(
        m,
        "VisualRequest",
        "validate",
        wrap_pyfunction!(visual_validate, m)?,
        false,
    )?;
    bind(
        m,
        "VisualRequest",
        "from_dict",
        wrap_pyfunction!(visual_from, m)?,
        true,
    )?;
    bind(
        m,
        "AudioRequest",
        "validate",
        wrap_pyfunction!(audio_validate, m)?,
        false,
    )?;
    bind(
        m,
        "AudioRequest",
        "to_dict",
        wrap_pyfunction!(audio_dict, m)?,
        false,
    )?;
    bind(
        m,
        "AudioRequest",
        "from_dict",
        wrap_pyfunction!(audio_from, m)?,
        true,
    )?;
    bind(
        m,
        "SFXRequest",
        "validate",
        wrap_pyfunction!(sfx_validate, m)?,
        false,
    )?;
    bind(
        m,
        "SFXRequest",
        "to_dict",
        wrap_pyfunction!(sfx_dict, m)?,
        false,
    )?;
    bind(
        m,
        "SFXRequest",
        "from_dict",
        wrap_pyfunction!(sfx_from, m)?,
        true,
    )?;
    bind(
        m,
        "RenderJobRequest",
        "validate",
        wrap_pyfunction!(render_validate, m)?,
        false,
    )?;
    bind(
        m,
        "RenderJobRequest",
        "to_dispatch",
        wrap_pyfunction!(dispatch, m)?,
        false,
    )?;
    bind(
        m,
        "RenderJobRequest",
        "to_dict",
        wrap_pyfunction!(render_dict, m)?,
        false,
    )?;
    bind(
        m,
        "RenderJobRequest",
        "from_dict",
        wrap_pyfunction!(render_from, m)?,
        true,
    )?;
    bind(
        m,
        "RenderJobResponse",
        "validate",
        wrap_pyfunction!(response_validate, m)?,
        false,
    )?;
    bind(
        m,
        "RenderJobResponse",
        "from_render_result",
        wrap_pyfunction!(from_render_result, m)?,
        true,
    )?;
    bind(
        m,
        "RenderJobResponse",
        "to_dict",
        wrap_pyfunction!(response_dict, m)?,
        false,
    )?;
    bind(
        m,
        "RenderJobResponse",
        "from_dict",
        wrap_pyfunction!(response_from, m)?,
        true,
    )?;
    bind(
        m,
        "ProcessInsightsRequest",
        "validate",
        wrap_pyfunction!(insights_validate, m)?,
        false,
    )?;
    bind(
        m,
        "ProcessInsightsRequest",
        "to_dict",
        wrap_pyfunction!(insights_dict, m)?,
        false,
    )?;
    bind(
        m,
        "ProcessInsightsRequest",
        "from_dict",
        wrap_pyfunction!(insights_from, m)?,
        true,
    )?;
    m.add(
        "__all__",
        vec![
            "VisualContext",
            "VisualRequest",
            "AudioRequest",
            "SFXRequest",
            "RenderJobRequest",
            "RenderJobResponse",
            "ProcessInsightsRequest",
            "BeatPersona",
            "BeatPersonas",
        ],
    )?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn planet_inputs_accept_typed_values_wire_aliases_and_original_validation_feedback() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(NAME)?;
            let json = py.import("json")?;
            let cases = json.call_method1(
                "loads",
                (include_str!("../tests/native/planet-envelopes.json"),),
            )?;
            for item in cases.try_iter()? {
                let row = item?;
                let name = row.get_item("name")?.extract::<String>()?;
                let class = m.getattr(&name)?;
                let input = row.get_item("input")?;
                let value = match row.get_item("mode")?.extract::<String>()?.as_str() {
                    "from_dict" => class.call_method1("from_dict", (input,))?,
                    "from_render_result" => {
                        class.call_method1("from_render_result", ("job", input))?
                    }
                    _ => class.call((), Some(input.cast::<PyDict>()?))?,
                };
                let data = py
                    .import("dataclasses")?
                    .call_method1("asdict", (&value,))?;
                let normalized =
                    json.call_method1("loads", (json.call_method1("dumps", (data,))?,))?;
                assert!(normalized.eq(row.get_item("value")?)?, "{row}");
                assert!(
                    value
                        .call_method0("validate")?
                        .eq(row.get_item("errors")?)?,
                    "{row}"
                );
                for (method, key) in [("to_dict", "out"), ("to_dispatch", "dispatch")] {
                    if row.contains(key)? {
                        assert!(value.call_method0(method)?.eq(row.get_item(key)?)?, "{row}");
                    }
                }
            }
            let kw = PyDict::new(py);
            kw.set_item("raw_insights", "bad")?;
            kw.set_item("run_brand_map", "bad")?;
            kw.set_item("window_days", 0)?;
            assert_eq!(
                m.getattr("ProcessInsightsRequest")?
                    .call((), Some(&kw))?
                    .call_method0("validate")?
                    .len()?,
                3
            );
            for (func, cls) in [
                ("_visual_context", "VisualContext"),
                ("_visual_beat_plan", "BeatPlan"),
                ("_visual_beat_personas", "BeatPersonas"),
            ] {
                let c = m.getattr(cls)?;
                let instance = if cls == "BeatPlan" {
                    c.call_method1("from_list", (PyList::empty(py),))?
                } else {
                    c.call0()?
                };
                assert!(m.call_method1(func, (&instance,))?.is(&instance));
            }
            Ok(())
        })
        .unwrap();
    }
    #[test]
    fn failed_render_receipt_keeps_its_failure_reason_even_if_a_url_is_present() {
        Python::attach(|py| -> PyResult<()> {
            let cls = py.import(NAME)?.getattr("RenderJobResponse")?;
            for status in ["", "completed", "failed", "cancelled"] {
                let result = PyDict::new(py);
                result.set_item("status", status)?;
                result.set_item("success", false)?;
                result.set_item("outputUrl", "https://example.test/partial.mp4")?;
                result.set_item("error", "render interrupted")?;
                let row = cls.call_method1("from_render_result", ("job", result))?;
                assert!(row.getattr("render_status")?.eq(if status == "cancelled" {
                    "cancelled"
                } else {
                    "failed"
                })?);
                assert!(row
                    .getattr("error")?
                    .get_item("reason")?
                    .eq("render interrupted")?);
            }
            Ok(())
        })
        .unwrap();
    }
}

#[cfg(test)]
mod legacy_input_tests {
    use super::*;
    #[test]
    fn missing_indices_versions_and_zero_length_render_results() {
        Python::attach(|py| -> PyResult<()> {
            let json = py.import("json")?;
            let beats = py.import("hiob_contracts.beat_personas")?;
            let class = beats.getattr("BeatPersona")?;
            for (raw, index, expected) in [(r#""abc""#, 3, 3), (r#""5""#, 0, 5), ("2.0", 0, 2)] {
                let row = PyDict::new(py);
                row.set_item("beat_index", json.call_method1("loads", (raw,))?)?;
                let kw = PyDict::new(py);
                kw.set_item("beat_index", index)?;
                assert!(class
                    .call_method("from_dict", (row,), Some(&kw))?
                    .getattr("beat_index")?
                    .eq(expected)?);
            }
            let rows =
                json.call_method1("loads", (r#"[{"beat_index":"bad","id":"a"},{"id":"b"}]"#,))?;
            let mut actual = Vec::new();
            for b in beats
                .getattr("BeatPersonas")?
                .call_method1("from_list", (rows,))?
                .try_iter()?
            {
                actual.push(b?.getattr("beat_index")?.extract::<i32>()?);
            }
            assert_eq!(actual, [0, 1]);
            let locks = py
                .import("hiob_contracts.element_locks")?
                .getattr("ElementLocks")?;
            for (raw, expected) in [
                (r#""2.5""#, 2),
                (r#""not_an_int""#, 0),
                ("null", 0),
                ("3", 3),
                ("true", 0),
            ] {
                let data = PyDict::new(py);
                data.set_item("version", json.call_method1("loads", (raw,))?)?;
                assert!(locks
                    .call_method1("from_dict", (data,))?
                    .getattr("version")?
                    .eq(expected)?);
            }
            let render = py.import(NAME)?.getattr("RenderJobResponse")?;
            for (raw, expected) in [
                (
                    r#"{"success":true,"outputUrl":"u","duration_s":0.0,"durationS":5.0}"#,
                    0.0,
                ),
                (r#"{"success":true,"durationS":5.0}"#, 5.0),
            ] {
                let row = json.call_method1("loads", (raw,))?;
                assert!(render
                    .call_method1("from_render_result", ("job", row))?
                    .getattr("duration_s")?
                    .eq(expected)?);
            }
            Ok(())
        })
        .unwrap()
    }
}
