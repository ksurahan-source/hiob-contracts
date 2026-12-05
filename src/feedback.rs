use crate::classes::{frozen_classes, instance_method};
use pyo3::prelude::*;
use pyo3::types::{PyCFunction, PyDict, PyTuple};
use pyo3::IntoPyObjectExt;
type Obj<'p> = Bound<'p, PyAny>;
fn get<'p>(row: &Obj<'p>, key: &str) -> PyResult<Obj<'p>> {
    row.call_method1("get", (key,))
}
fn or<'p>(v: Obj<'p>, otherwise: impl IntoPyObjectExt<'p>) -> PyResult<Obj<'p>> {
    if v.is_truthy()? {
        Ok(v)
    } else {
        otherwise.into_bound_py_any(v.py())
    }
}
fn dict_or_empty<'p>(v: Obj<'p>) -> PyResult<Obj<'p>> {
    let py = v.py();
    or(v, PyDict::new(py))
}
fn copy<'p>(out: &Bound<'p, PyDict>, row: &Obj<'p>, keys: &[&str]) -> PyResult<()> {
    for &k in keys {
        out.set_item(k, get(row, k)?)?;
    }
    Ok(())
}
#[pyfunction]
fn asdict<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.py()
        .import("dataclasses")?
        .call_method1("asdict", (obj,))
}

#[pyfunction]
fn reel_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut errors = vec![];
    for field in ["brand_slug", "run_id"] {
        if !obj.getattr(field)?.is_truthy()? {
            errors.push(format!("{field} 없음"));
        }
    }
    Ok(errors)
}
#[pyfunction]
fn reel_from_row<'p>(cls: &Obj<'p>, row: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let out = PyDict::new(py);
    let b = py.import("builtins")?;
    for (k, default) in [("brand_slug", ""), ("run_id", ""), ("source", "meta")] {
        out.set_item(k, row.call_method1("get", (k, default))?)?;
    }
    if get(row, "metric_date")?.is_truthy()? {
        out.set_item("metric_date", row.get_item("metric_date")?.str()?)?;
    } else {
        out.set_item("metric_date", py.None())?;
    }
    copy(&out, row, &["utm_content"])?;
    for k in ["impressions", "clicks", "thruplays", "leads", "purchases"] {
        out.set_item(
            k,
            b.call_method1("int", (row.call_method1("get", (k, 0))?,))?,
        )?;
    }
    for k in ["spend_krw", "revenue_krw"] {
        out.set_item(
            k,
            b.call_method1("float", (or(row.call_method1("get", (k, 0))?, 0)?,))?,
        )?;
    }
    cls.call((), Some(&out))
}
#[pyfunction]
fn reel_from_dict<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    cls.call_method1("from_row", (dict_or_empty(d.clone())?,))
}
fn ratio<'p>(obj: &Obj<'p>, numerator: &str, denominator: &str, places: u8) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let d = obj.getattr(denominator)?;
    if d.le(0)? {
        return Ok(py.None().into_bound(py));
    }
    py.import("builtins")?
        .call_method1("round", (obj.getattr(numerator)?.div(&d)?, places))
}
#[pyfunction]
fn roas<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    ratio(obj, "revenue_krw", "spend_krw", 3)
}
#[pyfunction]
fn ctr<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    ratio(obj, "clicks", "impressions", 4)
}

#[pyfunction]
fn defect_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut errors = vec![];
    if !obj.getattr("run_id")?.is_truthy()? {
        errors.push("run_id 필수".into());
    }
    let index = obj.getattr("beat_index")?;
    if index.lt(0)? {
        errors.push(format!("beat_index 음수: {index}"));
    }
    let metric = obj.getattr("metric")?;
    let allowed = obj.getattr("ALLOWED_METRICS")?;
    if !allowed.contains(&metric)? {
        errors.push(format!(
            "metric 미지원: {} (허용 {allowed})",
            metric.repr()?
        ));
    }
    for name in ["confidence", "arc_pct"] {
        let v = obj.getattr(name)?;
        if !(v.ge(0.0)? && v.le(1.0)?) {
            errors.push(format!("{name} 0~1 벗어남: {v}"));
        }
    }
    Ok(errors)
}
#[pyfunction]
fn actionable(obj: &Obj<'_>) -> PyResult<bool> {
    Ok(obj
        .getattr("confidence")?
        .ge(obj.getattr("CONFIDENCE_THRESHOLD")?)?
        && !obj.call_method0("validate")?.is_truthy()?)
}
#[pyfunction]
fn defect_from_dict<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let out = PyDict::new(py);
    let b = py.import("builtins")?;
    for k in ["run_id", "metric"] {
        out.set_item(k, d.call_method1("get", (k, ""))?.str()?)?;
    }
    out.set_item(
        "beat_index",
        b.call_method1("int", (or(get(d, "beat_index")?, 0)?,))?,
    )?;
    for k in ["value", "arc_pct", "confidence"] {
        out.set_item(k, b.call_method1("float", (or(get(d, k)?, 0.0)?,))?)?;
    }
    for k in ["treatment", "hint"] {
        out.set_item(k, or(get(d, k)?, "")?.str()?)?;
    }
    cls.call((), Some(&out))
}

#[pyfunction]
fn feedback_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut errors = vec![];
    if !obj.getattr("run_id")?.is_truthy()? {
        errors.push("run_id 필수".into());
    }
    let date = obj.getattr("metric_date")?;
    if !date.is_truthy()?
        || !obj
            .py()
            .import("re")?
            .call_method1("match", (r"^\d{4}-\d{2}-\d{2}$", &date))?
            .is_truthy()?
    {
        errors.push(format!("metric_date 형식 오류 (YYYY-MM-DD): {date}"));
    }
    let roas = obj.getattr("roas")?;
    if roas.lt(0)? {
        errors.push(format!("roas < 0 (음수 불가): {roas}"));
    }
    let ctr = obj.getattr("ctr")?;
    if ctr.lt(0)? || ctr.gt(1)? {
        errors.push(format!("ctr 범위 오류 (0-1): {ctr}"));
    }
    let spend = obj.getattr("spend_krw")?;
    if !spend.is_none() && spend.lt(0)? {
        errors.push(format!("spend_krw < 0 (음수 불가): {spend}"));
    }
    Ok(errors)
}
#[pyfunction]
fn feedback_from_dict<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let out = PyDict::new(py);
    for k in ["run_id", "metric_date"] {
        out.set_item(k, or(get(d, k)?, "")?)?;
    }
    for k in ["roas", "ctr"] {
        out.set_item(
            k,
            py.import("builtins")?
                .call_method1("float", (or(get(d, k)?, 0.0)?,))?,
        )?;
    }
    out.set_item(
        "learned_constraints",
        dict_or_empty(get(d, "learned_constraints")?)?,
    )?;
    copy(&out, d, &["spend_krw", "impressions", "conversions"])?;
    cls.call((), Some(&out))
}
#[pyfunction]
fn snapshot_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut errors = vec![];
    if !obj.getattr("run_id")?.is_truthy()? {
        errors.push("run_id 없음".into());
    }
    let status = obj.getattr("render_status")?;
    let rendering = status.eq("rendering")?;
    let completed = status.eq("completed")?;
    if !(rendering || completed || status.eq("pending")? || status.eq("failed")?) {
        errors.push(format!("render_status 미지원: {status}"));
    }
    if (rendering || completed) && !obj.getattr("gate_passed")?.is_truthy()? {
        errors.push("gate_passed=False인데 렌더 진행 (invariant 미증명)".into());
    }
    if completed && !obj.getattr("output_url")?.is_truthy()? {
        errors.push("completed인데 output_url 없음 (WS06 배송 다리 끊김)".into());
    }
    Ok(errors)
}
const SNAPSHOT_OPTIONAL: &[&str] = &[
    "preview_artifact_id",
    "final_artifact_id",
    "share_token",
    "rendered_at",
];
#[pyfunction]
fn snapshot_from_row<'p>(cls: &Obj<'p>, row: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let out = PyDict::new(py);
    let attrs = dict_or_empty(get(row, "attributes")?)?;
    let run = get(row, "run_id")?;
    out.set_item(
        "run_id",
        if run.is_truthy()? {
            run
        } else {
            or(get(row, "run")?, "")?
        },
    )?;
    out.set_item("selection", dict_or_empty(get(row, "selection")?)?)?;
    out.set_item(
        "render_status",
        row.call_method1("get", ("render_status", "pending"))?,
    )?;
    let url = get(row, "output_url")?;
    out.set_item(
        "output_url",
        if url.is_truthy()? {
            url
        } else {
            get(&attrs, "output_url")?
        },
    )?;
    out.set_item("gate_passed", get(&attrs, "gate_passed")?.is_truthy()?)?;
    copy(&out, row, SNAPSHOT_OPTIONAL)?;
    cls.call((), Some(&out))
}
#[pyfunction]
fn snapshot_from_dict<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let out = PyDict::new(py);
    let d = dict_or_empty(d.clone())?;
    out.set_item("run_id", or(get(&d, "run_id")?, "")?.str()?)?;
    out.set_item(
        "selection",
        py.get_type::<PyDict>()
            .call1((dict_or_empty(get(&d, "selection")?)?,))?,
    )?;
    out.set_item(
        "render_status",
        or(get(&d, "render_status")?, "pending")?.str()?,
    )?;
    copy(&out, &d, SNAPSHOT_OPTIONAL)?;
    copy(&out, &d, &["output_url"])?;
    out.set_item("gate_passed", get(&d, "gate_passed")?.is_truthy()?)?;
    cls.call((), Some(&out))
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let module = m.name()?.to_string();
    let mut slots: Vec<(&str, &str, Bound<'_, PyCFunction>)> = vec![];
    let (name, schema, validate, read) = match module.rsplit('.').next() {
        Some("reel_metric") => {
            slots.extend([
                ("roas", "property", wrap_pyfunction!(roas, m)?),
                ("ctr", "property", wrap_pyfunction!(ctr, m)?),
                (
                    "from_row",
                    "classmethod",
                    wrap_pyfunction!(reel_from_row, m)?,
                ),
            ]);
            (
                "ReelMetric",
                include_str!("schema/reel_metric.json"),
                wrap_pyfunction!(reel_validate, m)?,
                wrap_pyfunction!(reel_from_dict, m)?,
            )
        }
        Some("defect_signal") => {
            slots.push(("actionable", "property", wrap_pyfunction!(actionable, m)?));
            (
                "DefectSignal",
                include_str!("schema/defect_signal.json"),
                wrap_pyfunction!(defect_validate, m)?,
                wrap_pyfunction!(defect_from_dict, m)?,
            )
        }
        Some("composition_snapshot") => {
            slots.push((
                "from_row",
                "classmethod",
                wrap_pyfunction!(snapshot_from_row, m)?,
            ));
            (
                "CompositionSnapshot",
                include_str!("schema/composition_snapshot.json"),
                wrap_pyfunction!(snapshot_validate, m)?,
                wrap_pyfunction!(snapshot_from_dict, m)?,
            )
        }
        _ => (
            "FeedbackSignal",
            include_str!("schema/feedback_signal.json"),
            wrap_pyfunction!(feedback_validate, m)?,
            wrap_pyfunction!(feedback_from_dict, m)?,
        ),
    };
    let dc = py.import("dataclasses")?;
    m.add("dataclass", dc.getattr("dataclass")?)?;
    if name != "DefectSignal" {
        m.add("Optional", py.import("typing")?.getattr("Optional")?)?;
        m.add("asdict", dc.getattr("asdict")?)?;
        slots.push(("to_dict", "", wrap_pyfunction!(asdict, m)?));
    }
    if name == "CompositionSnapshot" || name == "FeedbackSignal" {
        m.add("field", dc.getattr("field")?)?;
    }
    frozen_classes(m, schema)?;
    let c = m.getattr(name)?;
    if name == "DefectSignal" {
        c.setattr(
            "ALLOWED_METRICS",
            PyTuple::new(py, ["ctr", "watch3s", "roas", "drop_off", "retention"])?,
        )?;
        c.setattr("CONFIDENCE_THRESHOLD", 0.75)?;
    }
    slots.extend([
        ("validate", "", validate),
        ("from_dict", "classmethod", read),
    ]);
    for (key, kind, func) in slots {
        let method = instance_method(m, name, key, func.into_any())?;
        c.setattr(
            key,
            if kind.is_empty() {
                method
            } else {
                py.import("builtins")?.call_method1(kind, (method,))?
            },
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feedback_wire_inputs_and_metric_properties() {
        Python::attach(|py| -> PyResult<()> {
            let cases = py
                .import("json")?
                .call_method1("loads", (include_str!("../tests/native/feedback.json"),))?;
            let dc = py.import("dataclasses")?;
            for row in cases.try_iter()? {
                let row = row?.cast_into::<PyDict>()?;
                let field = |name: &str| row.as_any().get_item(name);
                let class = py
                    .import(format!("hiob_contracts.{}", field("module")?))?
                    .getattr(field("cls")?.extract::<String>()?)?;
                let parsed =
                    class.call_method1(field("method")?.extract::<String>()?, (field("input")?,));
                if let Some(err) = row.get_item("error")? {
                    assert!(
                        parsed.unwrap_err().get_type(py).name()?.as_any().eq(err)?,
                        "{row}"
                    );
                    continue;
                }
                let v = parsed?;
                assert!(
                    dc.call_method1("asdict", (&v,))?.eq(field("result")?)?,
                    "{row}"
                );
                let validation = v.call_method0("validate");
                if let Some(err) = row.get_item("validation_error")? {
                    assert!(
                        validation
                            .unwrap_err()
                            .get_type(py)
                            .name()?
                            .as_any()
                            .eq(err)?,
                        "{row}"
                    );
                } else {
                    assert!(validation?.eq(field("validation")?)?, "{row}");
                }
                for (key, errors) in [("properties", false), ("property_errors", true)] {
                    if let Some(props) = row.get_item(key)? {
                        for (name, want) in props.cast::<PyDict>()?.iter() {
                            let value = v.getattr(name.extract::<String>()?);
                            if errors {
                                assert!(
                                    value.unwrap_err().get_type(py).name()?.as_any().eq(want)?,
                                    "{row}"
                                );
                            } else {
                                assert!(value?.eq(want)?, "{row}");
                            }
                        }
                    }
                }
            }
            Ok(())
        })
        .unwrap();
    }
}

#[cfg(test)]
mod defect_contract_test {
    use super::*;
    #[test]
    fn registered_defects_preserve_numeric_bounds_and_confidence_gate() {
        Python::attach(|py|->PyResult<()>{
            let sdk=py.import("hiob_contracts")?;let cls=sdk.getattr("DefectSignal")?;
            let json=py.import("json")?;let good=json.call_method1("loads",(r#"{"run_id":"run_x","beat_index":2,"metric":"ctr","value":0.012,"confidence":0.8}"#,))?.cast_into::<PyDict>()?;
            let obj=cls.call_method1("from_dict",(&good,))?;assert!(obj.call_method0("validate")?.is_empty()?);assert!(obj.getattr("actionable")?.is_truthy()?);for f in ["run_id","beat_index","metric"]{assert!(obj.getattr(f)?.eq(good.as_any().get_item(f)?)?);}
            let row=good.copy()?;row.set_item("confidence",0.5)?;assert!(!cls.call_method1("from_dict",(row,))?.getattr("actionable")?.is_truthy()?);
            for(key,raw)in[("confidence","1.7"),("arc_pct","2"),("beat_index","-1"),("metric",r#""vibes""#),("run_id",r#""""#)]{let row=good.copy()?;row.set_item(key,json.call_method1("loads",(raw,))?)?;let errors=cls.call_method1("from_dict",(row,))?.call_method0("validate")?.extract::<Vec<String>>()?;assert!(errors.iter().any(|e|e.contains(key)));}
            let row=json.call_method1("loads",(r#"{"run_id":"r","beat_index":"3","metric":"roas","value":"1.5"}"#,))?;let o=cls.call_method1("from_dict",(row,))?;assert!(o.getattr("beat_index")?.eq(3)?&&o.getattr("value")?.eq(1.5)?&&o.getattr("arc_pct")?.eq(0.0)?&&o.getattr("confidence")?.eq(0.0)?&&!o.getattr("actionable")?.is_truthy()?);
            assert!(sdk.call_method0("registered_contracts")?.contains("DefectSignal")?);
            let result=sdk.call_method1("validate_payload",("DefectSignal",&good))?;assert!(result.getattr("ok")?.is_truthy()?&&result.getattr("obj")?.is_instance(&cls)?);
            good.set_item("metric","bad")?;good.set_item("confidence",3.0)?;let error=sdk.call_method1("ensure_valid",("DefectSignal",good)).unwrap_err();assert!(error.value(py).is_instance(&sdk.getattr("ContractViolation")?)?);Ok(())
        }).unwrap()
    }
}
