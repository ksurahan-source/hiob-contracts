use crate::classes::{frozen_classes, instance_method};
use pyo3::exceptions::PyException;
use pyo3::prelude::*;
use pyo3::types::{PyCFunction, PyDict, PyList, PySlice, PyTuple};
use pyo3::IntoPyObjectExt;
type Obj<'p> = Bound<'p, PyAny>;
fn get<'p>(v: &Obj<'p>, key: &str) -> PyResult<Obj<'p>> {
    v.call_method1("get", (key,))
}
fn or<'p>(value: Obj<'p>, fallback: impl IntoPyObjectExt<'p>) -> PyResult<Obj<'p>> {
    if value.is_truthy()? {
        Ok(value)
    } else {
        fallback.into_bound_py_any(value.py())
    }
}
fn mapping<'p>(v: Obj<'p>) -> PyResult<Obj<'p>> {
    let py = v.py();
    or(v, PyDict::new(py))
}
fn optional_map<'p>(py: Python<'p>, v: Option<&Obj<'p>>) -> PyResult<Obj<'p>> {
    match v {
        Some(x) => mapping(x.clone()),
        None => Ok(PyDict::new(py).into_any()),
    }
}
fn from_modules(m: &Bound<'_, PyModule>, module: &str, keys: &[&str]) -> PyResult<()> {
    let source = m.py().import(module)?;
    for &k in keys {
        m.add(k, source.getattr(k)?)?;
    }
    Ok(())
}
fn attach<'p>(
    m: &Bound<'p, PyModule>,
    class: &str,
    name: &str,
    kind: &str,
    func: Bound<'p, PyCFunction>,
) -> PyResult<()> {
    let obj = instance_method(m, class, name, func.into_any())?;
    m.getattr(class)?.setattr(
        name,
        if kind.is_empty() {
            obj
        } else {
            m.py().import("builtins")?.call_method1(kind, (obj,))?
        },
    )
}
fn attrs<'p>(out: &Bound<'p, PyDict>, obj: &Obj<'p>, keys: &[&str]) -> PyResult<()> {
    for &k in keys {
        out.set_item(k, get(obj, k)?)?;
    }
    Ok(())
}

#[pyfunction]
fn answered_count(obj: &Obj<'_>) -> PyResult<usize> {
    let mut count = 0;
    for k in obj.getattr("FIELDS")?.try_iter()? {
        if or(obj.getattr(k?.extract::<String>()?)?, "")?
            .call_method0("strip")?
            .is_truthy()?
        {
            count += 1;
        }
    }
    Ok(count)
}
#[pyfunction]
fn intake_from_dict<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = mapping(d.clone())?;
    let py = cls.py();
    let kw = PyDict::new(py);
    for (index, k) in cls.getattr("FIELDS")?.try_iter()?.enumerate() {
        let k = k?;
        let mut value = d.call_method1("get", (&k,))?;
        if value.is_none() && !d.contains(&k)? {
            let legacy_key = format!("{}_{k}", index + 1);
            let mut legacy = get(&d, &format!("q{legacy_key}"))?;
            if !legacy.is_truthy()? {
                legacy = get(&d, &legacy_key)?;
            }
            if legacy.is_truthy()? {
                let text = legacy.str()?.call_method0("strip")?;
                if text.is_truthy()? {
                    value = text;
                }
            }
        }
        kw.set_item(&k, value)?;
    }
    cls.call((), Some(&kw))
}
#[pyfunction]
fn brief_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut errs = vec![];
    if !obj.getattr("brand_slug")?.is_truthy()? {
        errs.push("brand_slug 필수".into());
    }
    let style = obj.getattr("style")?;
    if style.is_truthy()? && !style.eq("photoreal")? && !style.eq("cute_illustration")? {
        errs.push(format!("style 미지원: {style}"));
    }
    Ok(errs)
}
#[pyfunction]
fn brief_from_dict<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let d = py.get_type::<PyDict>().call1((mapping(d.clone())?,))?;
    let out = PyDict::new(py);
    let brand = get(&d, "brand_slug")?;
    out.set_item(
        "brand_slug",
        if brand.is_truthy()? {
            brand
        } else {
            or(get(&d, "brand")?, "")?
        },
    )?;
    let intake_type = py
        .import("hiob_contracts.janus_brief")?
        .getattr("Intake13Q")?;
    let intake = get(&d, "intake")?;
    let intake = if intake.is_truthy()? {
        intake
    } else {
        let answers = get(&d, "intake_answers")?;
        if answers.is_truthy()? {
            answers
        } else {
            let legacy = get(&d, "intake_13q")?;
            let mut use_legacy = legacy.is_instance_of::<PyDict>()
                && legacy.is_truthy()?
                && !d.contains("intake")?
                && !d.contains("intake_answers")?;
            if use_legacy {
                for key in intake_type.getattr("FIELDS")?.try_iter()? {
                    if d.contains(key?)? {
                        use_legacy = false;
                        break;
                    }
                }
            }
            if use_legacy {
                legacy
            } else {
                d.clone()
            }
        }
    };
    out.set_item("intake", intake_type.call_method1("from_dict", (intake,))?)?;
    out.set_item("locale", d.call_method1("get", ("locale", "ko"))?)?;
    let style = get(&d, "style")?;
    out.set_item(
        "style",
        if style.is_truthy()? {
            style
        } else {
            get(&d, "persona_visual_style")?
        },
    )?;
    attrs(
        &out,
        &d,
        &[
            "vertical_mode",
            "protagonist",
            "reel_mode",
            "product",
            "listing_slug",
            "source_url",
            "request_text",
        ],
    )?;
    for k in ["request_interpretation", "voc"] {
        out.set_item(k, mapping(get(&d, k)?)?)?;
    }
    cls.call((), Some(&out))
}
#[pyfunction]
fn to_dict<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.py()
        .import("dataclasses")?
        .call_method1("asdict", (obj,))
}
pub fn janus(m: &Bound<'_, PyModule>) -> PyResult<()> {
    from_modules(m, "dataclasses", &["dataclass", "field", "asdict"])?;
    from_modules(m, "typing", &["Optional"])?;
    frozen_classes(m, include_str!("schema/janus_brief.json"))?;
    m.getattr("Intake13Q")?.setattr(
        "FIELDS",
        PyTuple::new(
            m.py(),
            [
                "identity",
                "usp",
                "voice_tone",
                "regulation",
                "price",
                "history",
                "audience",
                "jtbd",
                "pain",
                "blocker",
                "price_sensitivity",
                "objection",
                "proof",
            ],
        )?,
    )?;
    attach(
        m,
        "Intake13Q",
        "answered_count",
        "property",
        wrap_pyfunction!(answered_count, m)?,
    )?;
    attach(
        m,
        "Intake13Q",
        "from_dict",
        "classmethod",
        wrap_pyfunction!(intake_from_dict, m)?,
    )?;
    attach(
        m,
        "JanusBrief",
        "validate",
        "",
        wrap_pyfunction!(brief_validate, m)?,
    )?;
    attach(
        m,
        "JanusBrief",
        "to_dict",
        "",
        wrap_pyfunction!(to_dict, m)?,
    )?;
    attach(
        m,
        "JanusBrief",
        "from_dict",
        "classmethod",
        wrap_pyfunction!(brief_from_dict, m)?,
    )
}
#[pyfunction]
fn to_patch<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    let out = PyDict::new(obj.py());
    let b = obj.py().import("builtins")?;
    for k in ["start_ms", "duration_ms", "in_ms"] {
        let v = obj.getattr(k)?;
        if !v.is_none() {
            out.set_item(k, b.call_method1("int", (v,))?)?;
        }
    }
    Ok(out)
}
#[pyfunction]
fn rhythm_from_dict<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let d = mapping(d.clone())?;
    let out = PyDict::new(py);
    let edits = PyList::empty(py);
    let edit_type = py
        .import("hiob_contracts.cut_contract")?
        .getattr("ClipEdit")?;
    for value in or(get(&d, "edits")?, PyList::empty(py))?.try_iter()? {
        let e = value?;
        if e.is_instance_of::<PyDict>() {
            let args = PyDict::new(py);
            args.set_item("clip_id", or(get(&e, "clip_id")?, "")?.str()?)?;
            attrs(
                &args,
                &e,
                &["start_ms", "duration_ms", "in_ms", "split_at_ms"],
            )?;
            edits.append(edit_type.call((), Some(&args))?)?;
        }
    }
    for k in ["id", "kind", "title", "reason"] {
        out.set_item(k, or(get(&d, k)?, "")?.str()?)?;
    }
    let b = py.import("builtins")?;
    out.set_item(
        "delta_ms",
        b.call_method1("int", (or(get(&d, "delta_ms")?, 0)?,))?,
    )?;
    out.set_item("edits", edits)?;
    out.set_item(
        "confidence",
        b.call_method1("float", (or(get(&d, "confidence")?, 0.5)?,))?,
    )?;
    cls.call((), Some(&out))
}
pub fn cut(m: &Bound<'_, PyModule>) -> PyResult<()> {
    from_modules(m, "dataclasses", &["dataclass", "field"])?;
    from_modules(m, "typing", &["Optional"])?;
    m.add(
        "SUGGESTION_KINDS",
        PyTuple::new(
            m.py(),
            [
                "snap_word",
                "snap_beat",
                "split_long",
                "trim_silence",
                "pace",
            ],
        )?,
    )?;
    frozen_classes(m, include_str!("schema/cut_contract.json"))?;
    attach(
        m,
        "ClipEdit",
        "to_patch",
        "",
        wrap_pyfunction!(to_patch, m)?,
    )?;
    attach(
        m,
        "RhythmSuggestion",
        "from_dict",
        "classmethod",
        wrap_pyfunction!(rhythm_from_dict, m)?,
    )
}
#[pyfunction]
fn _norm<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    or(value.clone(), "")?
        .str()?
        .call_method0("strip")?
        .call_method0("lower")
}
#[pyfunction(signature=(brief,attrs=None,brand=None))]
fn resolve_locale_pack<'p>(
    brief: &Obj<'p>,
    attrs: Option<&Obj<'p>>,
    brand: Option<&Obj<'p>>,
) -> PyResult<Obj<'p>> {
    let py = brief.py();
    let brief = mapping(brief.clone())?;
    let attrs = optional_map(py, attrs)?;
    let brand = optional_map(py, brand)?;
    let m = py.import("hiob_contracts.locale_pack")?;
    let index = m.getattr("_ALIAS_INDEX")?;
    let lookup = |v: Obj<'p>| -> PyResult<Obj<'p>> {
        let key = m.call_method1("_norm", (v,))?;
        if key.is_truthy()? && index.contains(&key)? {
            index.get_item(key)
        } else {
            Ok(py.None().into_bound(py))
        }
    };
    let loc = lookup(get(&brief, "locale")?)?;
    if !loc.is_none() {
        return Ok(loc);
    }
    let mut legacy = get(&brief, "language")?;
    if !legacy.is_truthy()? {
        legacy = get(&attrs, "language")?;
    }
    if !legacy.is_truthy()? {
        legacy = get(&brief, "lang")?;
    }
    let pack = lookup(legacy)?;
    if !pack.is_none() {
        return Ok(pack);
    }
    lookup(get(&brand, "language")?)
}
pub fn locale(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    from_modules(m, "dataclasses", &["dataclass"])?;
    from_modules(m, "typing", &["Any"])?;
    frozen_classes(m, include_str!("schema/locale_pack.json"))?;
    let packs = PyDict::new(py);
    let lookup = PyDict::new(py);
    for (code, aliases, provider, language) in [
        (
            "ko",
            &["ko", "kor", "korean", "ko-kr", "ko_kr"][..],
            "typecast",
            "kor",
        ),
        (
            "en",
            &["en", "eng", "english", "en-us", "en_us"],
            "elevenlabs",
            "eng",
        ),
    ] {
        let pack = m.getattr("LocalePack")?.call1((
            code,
            PyTuple::new(py, aliases)?,
            provider,
            language,
            "Korean",
        ))?;
        packs.set_item(code, &pack)?;
        for &alias in aliases {
            lookup.set_item(alias, &pack)?;
        }
    }
    m.add("LOCALE_PACKS", packs)?;
    m.add("_ALIAS_INDEX", lookup)?;
    m.add_function(wrap_pyfunction!(_norm, m)?)?;
    m.add_function(wrap_pyfunction!(resolve_locale_pack, m)?)
}
#[pyfunction]
fn decision_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut e = vec![];
    for k in ["stage", "decision"] {
        if !obj.getattr(k)?.is_truthy()? {
            e.push(format!("{k} 필수"));
        }
    }
    for k in ["brief", "upstream", "persona"] {
        if !obj.getattr(k)?.is_instance_of::<PyDict>() {
            e.push(format!("{k}는 dict여야 함"));
        }
    }
    Ok(e)
}
#[pyfunction]
fn is_reel_global(obj: &Obj<'_>) -> PyResult<bool> {
    obj.getattr("beat_index")?.lt(0)
}
#[pyfunction]
fn to_prompt_context(obj: &Obj<'_>) -> PyResult<String> {
    let mut parts = vec![format!(
        "[결정] stage={} decision={}",
        obj.getattr("stage")?,
        obj.getattr("decision")?
    )];
    if !obj.getattr("is_reel_global")?.is_truthy()? {
        parts.push(format!("beat_index={}", obj.getattr("beat_index")?));
    }
    let persona = obj.getattr("persona")?;
    let mut pid = get(&persona, "persona_id")?;
    if !pid.is_truthy()? {
        pid = get(&persona, "id")?;
    }
    if pid.is_truthy()? {
        parts.push(format!("persona={pid}"));
    }
    let interpretation = get(&obj.getattr("brief")?, "request_interpretation")?;
    if interpretation.is_instance_of::<PyDict>() {
        let t = get(&interpretation, "target_persona_narrow")?;
        if t.is_truthy()? {
            parts.push(format!("세부타겟={t}"));
        }
    }
    Ok(parts.join(" · "))
}
#[pyfunction(signature=(ctx,llm,heuristic,*,parse=None))]
fn resolve_decision<'p>(
    ctx: &Obj<'p>,
    llm: &Obj<'p>,
    heuristic: &Obj<'p>,
    parse: Option<&Obj<'p>>,
) -> PyResult<Obj<'p>> {
    if llm.is_none() {
        return heuristic.call1((ctx,));
    }
    let attempt = (|| {
        let raw = llm.call1((ctx.call_method0("to_prompt_context")?,))?;
        if let Some(f) = parse {
            f.call1((raw,))
        } else if raw.is_truthy()? {
            Ok(raw)
        } else {
            heuristic.call1((ctx,))
        }
    })();
    match attempt {
        Err(e) if e.is_instance_of::<PyException>(ctx.py()) => heuristic.call1((ctx,)),
        other => other,
    }
}
pub fn decision(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    from_modules(m, "dataclasses", &["dataclass", "field"])?;
    from_modules(m, "typing", &["Any", "Callable", "Optional"])?;
    let s = py.import("builtins")?.getattr("str")?;
    m.add(
        "DecisionCallable",
        m.getattr("Callable")?
            .get_item((PyList::new(py, [&s])?, &s))?,
    )?;
    frozen_classes(m, include_str!("schema/decision_callable.json"))?;
    m.getattr("DecisionContext")?.setattr(
        "ALLOWED_STAGES",
        PyTuple::new(
            py,
            [
                "ares", "athena", "artemis", "orpheus", "apollo", "atropos", "star",
            ],
        )?,
    )?;
    attach(
        m,
        "DecisionContext",
        "validate",
        "",
        wrap_pyfunction!(decision_validate, m)?,
    )?;
    attach(
        m,
        "DecisionContext",
        "is_reel_global",
        "property",
        wrap_pyfunction!(is_reel_global, m)?,
    )?;
    attach(
        m,
        "DecisionContext",
        "to_prompt_context",
        "",
        wrap_pyfunction!(to_prompt_context, m)?,
    )?;
    m.add_function(wrap_pyfunction!(resolve_decision, m)?)
}

#[pyfunction]
fn get_realm_preset<'p>(realm: &Obj<'p>) -> PyResult<Obj<'p>> {
    realm
        .py()
        .import("hiob_contracts.six_realm")?
        .getattr("REALM_CRAFT_PRESETS")?
        .call_method1("get", (realm,))
}
#[pyfunction]
fn get_sfx_cue_for_emotion<'p>(emotion: &Obj<'p>) -> PyResult<Obj<'p>> {
    let normalized = or(emotion.clone(), "")?.str()?.call_method0("strip")?;
    emotion
        .py()
        .import("hiob_contracts.six_realm")?
        .getattr("REALM_TO_SFX_CUE")?
        .call_method1("get", (normalized, ""))
}
pub fn realms(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    from_modules(m, "typing", &["TypedDict"])?;
    let fields = PyDict::new(py);
    let opts = PyDict::new(py);
    opts.set_item("module", m.name()?)?;
    let ty = py
        .import("typing")?
        .call_method("ForwardRef", ("str",), Some(&opts))?;
    for k in ["caption_position", "sfx_category", "transition"] {
        fields.set_item(k, &ty)?;
    }
    let preset = m.call_method1("TypedDict", ("SixDoPreset", fields))?;
    preset.setattr("__module__", m.name()?)?;
    m.add("SixDoPreset", preset)?;
    let values = py
        .import("json")?
        .call_method1("loads", (include_str!("schema/realms.json"),))?;
    for (k, v) in values.cast::<PyDict>()?.iter() {
        m.setattr(k.extract::<String>()?, v)?;
    }
    m.add_function(wrap_pyfunction!(get_realm_preset, m)?)?;
    m.add_function(wrap_pyfunction!(get_sfx_cue_for_emotion, m)?)
}
fn dict_or_new<'p>(v: Obj<'p>) -> Bound<'p, PyDict> {
    let py = v.py();
    v.cast_into::<PyDict>().unwrap_or_else(|_| PyDict::new(py))
}
fn strip_limit<'p>(v: Obj<'p>, fallback: &str, limit: isize) -> PyResult<Obj<'p>> {
    let py = v.py();
    or(v, fallback)?
        .str()?
        .call_method0("strip")?
        .get_item(PySlice::new(py, 0, limit, 1))
}
#[pyfunction]
fn normalize_evidence_item<'p>(raw: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = raw.py();
    let Ok(data) = raw.cast::<PyDict>() else {
        return Ok(PyDict::new(py).into_any());
    };
    let src = dict_or_new(get(raw, "sources")?);
    let masks = PyDict::new(py);
    let mut confirmed = 0;
    for key in py
        .import("hiob_contracts.dossier_contract")?
        .getattr("SOURCE_KEYS")?
        .try_iter()?
    {
        let key = key?;
        let enabled = src.call_method1("get", (&key,))?.is_truthy()?;
        masks.set_item(key, enabled)?;
        if enabled {
            confirmed += 1;
        }
    }
    let out = data.copy()?;
    out.set_item("claim", strip_limit(get(raw, "claim")?, "", 300)?)?;
    out.set_item("role", strip_limit(get(raw, "role")?, "usp", 24)?)?;
    out.set_item("sources", &masks)?;
    out.set_item("confirmed_count", confirmed)?;
    out.set_item(
        "contradiction",
        masks.as_any().get_item("intake")?.is_truthy()?
            && !masks.as_any().get_item("detail_page")?.is_truthy()?
            && !masks.as_any().get_item("naver")?.is_truthy()?,
    )?;
    let refs = PyList::empty(py);
    for r in or(get(raw, "source_refs")?, PyList::empty(py))?.try_iter()? {
        let r = r?;
        if r.is_truthy()? {
            refs.append(r.str()?.get_item(PySlice::new(py, 0, 300, 1))?)?;
        }
    }
    out.set_item(
        "source_refs",
        refs.as_any().get_item(PySlice::new(py, 0, 6, 1))?,
    )?;
    let key = or(get(raw, "asset_key")?, "")?.str()?;
    out.set_item("asset_key", or(key.into_any(), py.None())?)?;
    Ok(out.into_any())
}
#[pyfunction]
fn normalize_dossier<'p>(raw: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = raw.py();
    let data = dict_or_new(raw.clone());
    let out = data.copy()?;
    let evidence = PyList::empty(py);
    let mut count = 0;
    let module = py.import("hiob_contracts.dossier_contract")?;
    for item in or(get(data.as_any(), "evidence")?, PyList::empty(py))?.try_iter()? {
        let item = item?;
        if item.is_instance_of::<PyDict>() {
            let e = module.call_method1("normalize_evidence_item", (item,))?;
            if get(&e, "claim")?.is_truthy()? {
                if get(&e, "contradiction")?.is_truthy()? {
                    count += 1;
                }
                evidence.append(e)?;
            }
        }
    }
    let t = dict_or_new(get(data.as_any(), "tone")?);
    let tone = PyDict::new(py);
    for (k, len) in [("voice", 200), ("basis", 300)] {
        tone.set_item(k, strip_limit(get(t.as_any(), k)?, "", len)?)?;
    }
    for (k, v) in t.iter() {
        if !k.eq("voice")? && !k.eq("basis")? {
            tone.set_item(k, v)?;
        }
    }
    out.set_item("version", 1)?;
    out.set_item("evidence", evidence)?;
    out.set_item("tone", tone)?;
    out.set_item("corpus", dict_or_new(get(data.as_any(), "corpus")?))?;
    out.set_item("contradiction_count", count)?;
    Ok(out.into_any())
}
#[pyfunction]
fn dossier_brief_block(dossier: &Obj<'_>) -> PyResult<String> {
    let py = dossier.py();
    if !dossier.is_instance_of::<PyDict>() || !get(dossier, "evidence")?.is_truthy()? {
        return Ok(String::new());
    }
    let mut lines =
        vec!["[검증된 사회적 증거 — 4소스 교차 확인, 이 목록 밖의 수치·주장 날조 금지]".to_owned()];
    let keys = py
        .import("hiob_contracts.dossier_contract")?
        .getattr("SOURCE_KEYS")?;
    for item in dossier
        .get_item("evidence")?
        .get_item(PySlice::new(py, 0, 8, 1))?
        .try_iter()?
    {
        let e = item?;
        let src = mapping(get(&e, "sources")?)?;
        let mut tags = String::new();
        for k in keys.try_iter()? {
            tags.push(if src.call_method1("get", (k?,))?.is_truthy()? {
                '✓'
            } else {
                '·'
            });
        }
        let flag = if get(&e, "contradiction")?.is_truthy()? {
            " ⚠️모순(사람확인 전 사용금지)"
        } else {
            ""
        };
        lines.push(format!(
            "- [{}] {} (13Q상세네이버판매={tags}){flag}",
            get(&e, "role")?,
            get(&e, "claim")?
        ));
    }
    let voice = get(&mapping(get(dossier, "tone")?)?, "voice")?;
    if voice.is_truthy()? {
        lines.push(format!("[확정 톤앤매너] {voice}"));
    }
    Ok(lines.join("\n"))
}
pub fn dossier(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    from_modules(m, "typing", &["Any"])?;
    m.add(
        "SOURCE_KEYS",
        PyTuple::new(py, ["intake", "detail_page", "naver", "sales_page"])?,
    )?;
    m.add(
        "EVIDENCE_ROLES",
        PyTuple::new(
            py,
            ["review", "usage", "before_after", "spec", "price", "usp"],
        )?,
    )?;
    m.add_function(wrap_pyfunction!(normalize_evidence_item, m)?)?;
    m.add_function(wrap_pyfunction!(normalize_dossier, m)?)?;
    m.add_function(wrap_pyfunction!(dossier_brief_block, m)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_janus_intake_retains_answers_without_overriding_current_fields() -> PyResult<()> {
        Python::attach(|py| {
            let contracts = py.import("hiob_contracts.janus_brief")?;
            let intake_type = contracts.getattr("Intake13Q")?;
            let parse_brief = contracts.getattr("JanusBrief")?.getattr("from_dict")?;
            let legacy = PyDict::new(py);
            let canonical = PyDict::new(py);
            for (index, name) in intake_type.getattr("FIELDS")?.try_iter()?.enumerate() {
                let name = name?.extract::<String>()?;
                let number_key = format!("{}_{name}", index + 1);
                let key = if index % 2 == 0 {
                    format!("q{number_key}")
                } else {
                    number_key
                };
                legacy.set_item(&key, format!(" 답변 {index} "))?;
                canonical.set_item(&name, format!("답변 {index}"))?;
            }
            let expected = intake_type.call((), Some(&canonical))?;
            let intake = intake_type.call_method1("from_dict", (&legacy,))?;
            assert!(intake.eq(&expected)?);
            assert_eq!(intake.getattr("answered_count")?.extract::<u8>()?, 13);

            let raw = PyDict::new(py);
            raw.set_item("brand_slug", "example")?;
            raw.set_item("intake_13q", &legacy)?;
            let brief = parse_brief.call1((&raw,))?;
            assert!(brief.getattr("intake")?.eq(&expected)?);
            let serialized = brief.call_method0("to_dict")?;
            assert!(serialized.get_item("intake")?.eq(&canonical)?);
            assert!(parse_brief.call1((serialized,))?.eq(&brief)?);

            for key in ["intake", "intake_answers"] {
                let current = PyDict::new(py);
                current.set_item("audience", "새 고객")?;
                current.set_item("q7_audience", "이전 고객")?;
                current.set_item("identity", py.None())?;
                current.set_item("q1_identity", "이전 제품")?;
                raw.set_item(key, &current)?;
                let intake = parse_brief.call1((&raw,))?.getattr("intake")?;
                assert!(intake.getattr("audience")?.eq("새 고객")?);
                assert!(intake.getattr("identity")?.is_none());
                for cleared in [&py.None().into_bound(py), PyDict::new(py).as_any()] {
                    raw.set_item(key, cleared)?;
                    let intake = parse_brief.call1((&raw,))?.getattr("intake")?;
                    assert!(intake.getattr("audience")?.is_none());
                }
                raw.del_item(key)?;
            }
            raw.set_item("audience", "직접 저장된 현재 고객")?;
            assert!(parse_brief
                .call1((&raw,))?
                .getattr("intake")?
                .getattr("audience")?
                .eq("직접 저장된 현재 고객")?);
            Ok(())
        })
    }

    #[test]
    fn input_output_vectors() {
        Python::attach(|py| -> PyResult<()> {
            let json = py.import("json")?;
            let ds = py.import("dataclasses")?;
            let rows =
                json.call_method1("loads", (include_str!("../tests/native/briefs.json"),))?;
            for row in rows.try_iter()? {
                let r = row?.cast_into::<PyDict>()?;
                let fld = |k: &str| r.as_any().get_item(k);
                let module = py.import(format!("hiob_contracts.{}", fld("mod")?))?;
                let mut f = module.into_any();
                for part in fld("fn")?.extract::<String>()?.split('.') {
                    f = f.getattr(part)?;
                }
                let args =
                    PyTuple::new(py, fld("args")?.try_iter()?.collect::<PyResult<Vec<_>>>()?)?;
                let observed = (|| -> PyResult<Obj<'_>> {
                    let mut result = f.call1(args)?;
                    if let Some(k) = r.get_item("get")? {
                        result = result.getattr(k.extract::<String>()?)?;
                    }
                    if let Some(k) = r.get_item("call")? {
                        result = result.call_method0(k.extract::<String>()?)?;
                    }
                    if ds.call_method1("is_dataclass", (&result,))?.is_truthy()? {
                        result = ds.call_method1("asdict", (result,))?;
                    }
                    json.call_method1("loads", (json.call_method1("dumps", (result,))?,))
                })();
                if let Some(e) = r.get_item("error")? {
                    assert!(
                        observed.unwrap_err().get_type(py).name()?.as_any().eq(e)?,
                        "{r}"
                    );
                } else {
                    assert!(observed?.eq(fld("out")?)?, "{r}");
                }
            }
            Ok(())
        })
        .unwrap();
    }
    #[test]
    fn decision_injection_and_fallback() {
        Python::attach(|py| -> PyResult<()> {
            let sdk = py.import("hiob_contracts.decision_callable")?;
            let mock = py.import("unittest.mock")?.getattr("Mock")?;
            let opts = PyDict::new(py);
            opts.set_item("return_value", "local")?;
            let heuristic = mock.call((), Some(&opts))?;
            let ctx = sdk.getattr("DecisionContext")?.call1(("ares", "emotion"))?;
            assert_eq!(ctx.call_method0("validate")?.len()?, 0);
            assert!(ctx.getattr("is_reel_global")?.is_truthy()?);
            assert!(ctx
                .call_method0("to_prompt_context")?
                .eq("[결정] stage=ares decision=emotion")?);
            assert!(sdk
                .call_method1("resolve_decision", (&ctx, py.None(), &heuristic))?
                .eq("local")?);
            for (raw, expected) in [("result", "result"), ("", "local")] {
                opts.set_item("return_value", raw)?;
                let llm = mock.call((), Some(&opts))?;
                assert!(sdk
                    .call_method1("resolve_decision", (&ctx, &llm, &heuristic))?
                    .eq(expected)?);
                llm.call_method1(
                    "assert_called_once_with",
                    (ctx.call_method0("to_prompt_context")?,),
                )?;
            }
            opts.clear();
            opts.set_item(
                "side_effect",
                py.get_type::<pyo3::exceptions::PyValueError>(),
            )?;
            let failing = mock.call((), Some(&opts))?;
            assert!(sdk
                .call_method1("resolve_decision", (&ctx, &failing, &heuristic))?
                .eq("local")?);
            opts.clear();
            opts.set_item("return_value", "parsed")?;
            let parse = mock.call((), Some(&opts))?;
            opts.clear();
            opts.set_item("parse", &parse)?;
            assert!(sdk
                .call_method(
                    "resolve_decision",
                    (&ctx, &heuristic, &heuristic),
                    Some(&opts)
                )?
                .eq("parsed")?);
            parse.call_method1("assert_called_once_with", ("local",))?;
            let details = PyDict::new(py);
            let persona = PyDict::new(py);
            persona.set_item("id", "lead")?;
            let interpretation = PyDict::new(py);
            interpretation.set_item("target_persona_narrow", "adult")?;
            let brief = PyDict::new(py);
            brief.set_item("request_interpretation", interpretation)?;
            details.set_item("persona", persona)?;
            details.set_item("brief", brief)?;
            details.set_item("beat_index", 2)?;
            let global = sdk
                .getattr("DecisionContext")?
                .call(("", ""), Some(&details))?;
            assert!(global
                .call_method0("validate")?
                .eq(["stage 필수", "decision 필수"])?);
            assert!(!global.getattr("is_reel_global")?.is_truthy()?);
            assert!(global
                .call_method0("to_prompt_context")?
                .eq("[결정] stage= decision= · beat_index=2 · persona=lead · 세부타겟=adult")?);
            Ok(())
        })
        .unwrap();
    }
}
