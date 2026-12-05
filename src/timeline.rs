use pyo3::{
    prelude::*,
    types::{PyDict, PyFrozenSet, PyString},
};
use sha2::{Digest, Sha256};

type Obj<'p> = Bound<'p, PyAny>;
const PATH: &str = "/v1/render";
const KEYS: [&str; 7] = [
    "snapshot_id",
    "run_id",
    "input_props",
    "composition",
    "mode",
    "approvedFinalRender",
    "_gatesApproved",
];

fn stripped_nonblank<'p>(value: Option<&Obj<'p>>) -> PyResult<Option<Obj<'p>>> {
    if let Some(value) = value {
        if value.is_truthy()? {
            let stripped = value.str()?.call_method0("strip")?;
            if stripped.is_truthy()? {
                return Ok(Some(stripped));
            }
        }
    }
    Ok(None)
}
#[pyfunction]
fn normalize_render_dispatch_url(url: Option<&Obj<'_>>) -> PyResult<Option<String>> {
    let Some(value) = stripped_nonblank(url)? else {
        return Ok(None);
    };
    let u: String = value.extract()?;
    let split = || -> PyResult<Option<String>> {
        let parser = value.py().import("urllib.parse")?;
        let parts = parser.call_method1("urlsplit", (&value,))?;
        let scheme = parts.getattr("scheme")?;
        let netloc = parts.getattr("netloc")?;
        if !scheme.is_truthy()? || !netloc.is_truthy()? {
            return Ok(None);
        }
        if parts
            .getattr("path")?
            .call_method1("rstrip", ("/",))?
            .eq(PATH)?
        {
            return Ok(Some(u.clone()));
        }
        parser
            .call_method1(
                "urlunsplit",
                ((
                    scheme,
                    netloc,
                    PATH,
                    parts.getattr("query")?,
                    parts.getattr("fragment")?,
                ),),
            )?
            .extract()
            .map(Some)
    };
    if let Ok(Some(full)) = split() {
        return Ok(Some(full));
    }
    let trimmed = u.trim_end_matches('/');
    Ok(Some(if trimmed.ends_with(PATH) {
        trimmed.into()
    } else {
        format!("{trimmed}{PATH}")
    }))
}
fn using_or<'p>(value: Obj<'p>, fallback: Obj<'p>) -> PyResult<Obj<'p>> {
    Ok(if value.is_truthy()? { value } else { fallback })
}
#[pyfunction(signature=(*,run_id,snapshot=None,render_job_id=None),text_signature="(*, run_id, snapshot=None, render_job_id='')")]
fn stable_snapshot_id(
    py: Python<'_>,
    run_id: &Obj<'_>,
    snapshot: Option<&Obj<'_>>,
    render_job_id: Option<&Obj<'_>>,
) -> PyResult<String> {
    if let Some(job) = stripped_nonblank(render_job_id)? {
        return job.extract();
    }
    let snap = snapshot
        .and_then(|s| s.cast::<PyDict>().ok())
        .cloned()
        .unwrap_or_else(|| PyDict::new(py));
    let id = snap.call_method1("get", ("id",))?;
    let id = if id.is_truthy()? {
        id
    } else {
        snap.call_method1("get", ("snapshot_id",))?
    };
    if let Some(id) = stripped_nonblank(Some(&id))? {
        return id.extract();
    }
    let material = PyDict::new(py);
    material.set_item("run_id", run_id)?;
    material.set_item(
        "selection",
        using_or(
            snap.call_method1("get", ("selection",))?,
            PyDict::new(py).into_any(),
        )?,
    )?;
    material.set_item(
        "render_status",
        using_or(
            snap.call_method1("get", ("render_status",))?,
            PyString::new(py, "pending").into_any(),
        )?,
    )?;
    material.set_item(
        "gate_passed",
        snap.call_method1("get", ("gate_passed", false))?
            .is_truthy()?,
    )?;
    let kw = PyDict::new(py);
    kw.set_item("sort_keys", true)?;
    kw.set_item("ensure_ascii", false)?;
    kw.set_item("default", py.get_type::<PyString>())?;
    let encoded = py
        .import("json")?
        .call_method("dumps", (material,), Some(&kw))?
        .call_method1("encode", ("utf-8",))?;
    let digest = Sha256::digest(encoded.extract::<&[u8]>()?);
    Ok(format!("snap-{}", &format!("{digest:x}")[..24]))
}
fn copied_dict<'p>(py: Python<'p>, value: Option<&Obj<'p>>) -> PyResult<Bound<'p, PyDict>> {
    if let Some(value) = value {
        if value.is_truthy()? {
            return Ok(py.get_type::<PyDict>().call1((value,))?.cast_into()?);
        }
    }
    Ok(PyDict::new(py))
}
fn enabled(value: Option<&Obj<'_>>) -> PyResult<bool> {
    value
        .map(Bound::is_truthy)
        .transpose()
        .map(Option::unwrap_or_default)
}
#[pyfunction(signature=(*,run_id,snapshot_id,input_props,mode=None,approved_final_render=None,gates_approved=None,callback_url=None),text_signature="(*, run_id, snapshot_id, input_props, mode='final', approved_final_render=False, gates_approved=False, callback_url=None)")]
#[allow(clippy::too_many_arguments)] // Existing keyword-only SDK signature.
fn build_timeline_v2_payload<'p>(
    py: Python<'p>,
    run_id: &Obj<'p>,
    snapshot_id: &Obj<'p>,
    input_props: &Obj<'p>,
    mode: Option<&Obj<'p>>,
    approved_final_render: Option<&Obj<'p>>,
    gates_approved: Option<&Obj<'p>>,
    callback_url: Option<&Obj<'p>>,
) -> PyResult<Bound<'p, PyDict>> {
    let props = copied_dict(py, Some(input_props))?;
    props.set_item("_gatesApproved", enabled(gates_approved)?)?;
    if snapshot_id.is_truthy()? && !props.call_method1("get", ("snapshotId",))?.is_truthy()? {
        props.set_item("snapshotId", snapshot_id)?;
    }
    let out = PyDict::new(py);
    out.set_item("snapshot_id", snapshot_id.str()?)?;
    out.set_item("run_id", run_id.str()?)?;
    out.set_item("input_props", props)?;
    out.set_item("composition", "timelineV2")?;
    let mode = match mode {
        Some(v) if v.is_truthy()? => v.str()?,
        _ => PyString::new(py, "final"),
    };
    out.set_item("mode", mode)?;
    out.set_item("approvedFinalRender", enabled(approved_final_render)?)?;
    out.set_item("_gatesApproved", enabled(gates_approved)?)?;
    if let Some(cb) = stripped_nonblank(callback_url)? {
        out.set_item("callback_url", cb)?;
    }
    Ok(out)
}
#[pyfunction(signature=(*,run_id,snapshot_id,input_props,gates_approved,approved_final_render,callback_url=None,approval_receipt_ref=None,snapshot=None))]
#[allow(clippy::too_many_arguments)] // Existing keyword-only SDK signature.
fn hephaestus_render_node_input<'p>(
    py: Python<'p>,
    run_id: &Obj<'p>,
    snapshot_id: &Obj<'p>,
    input_props: &Obj<'p>,
    gates_approved: &Obj<'p>,
    approved_final_render: &Obj<'p>,
    callback_url: Option<&Obj<'p>>,
    approval_receipt_ref: Option<&Obj<'p>>,
    snapshot: Option<&Obj<'p>>,
) -> PyResult<Bound<'p, PyDict>> {
    let receipt = stripped_nonblank(approval_receipt_ref)?;
    let snap = copied_dict(py, snapshot)?;
    snap.call_method1("setdefault", ("run_id", run_id))?;
    snap.call_method1("setdefault", ("id", snapshot_id))?;
    snap.call_method1("setdefault", ("gate_passed", gates_approved.is_truthy()?))?;
    let out = PyDict::new(py);
    out.set_item("run_id", run_id)?;
    out.set_item("snapshot", snap)?;
    out.set_item("render_job_id", snapshot_id)?;
    out.set_item(
        "mode",
        if receipt.is_some() {
            "final"
        } else {
            "preview"
        },
    )?;
    out.set_item("input_props", copied_dict(py, Some(input_props))?)?;
    out.set_item("gates_approved", gates_approved.is_truthy()?)?;
    out.set_item("approved_final_render", approved_final_render.is_truthy()?)?;
    if let Some(receipt) = receipt {
        out.set_item("approval_receipt_ref", receipt)?;
    }
    if let Some(cb) = callback_url {
        if cb.is_truthy()? {
            out.set_item("callback_url", cb)?;
        }
    }
    Ok(out)
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    m.add("TIMELINE_V2_PAYLOAD_KEYS", PyFrozenSet::new(py, KEYS)?)?;
    m.add("_RENDER_PATH", PATH)?;
    m.add_function(wrap_pyfunction!(normalize_render_dispatch_url, m)?)?;
    m.add_function(wrap_pyfunction!(stable_snapshot_id, m)?)?;
    m.add_function(wrap_pyfunction!(build_timeline_v2_payload, m)?)?;
    m.add_function(wrap_pyfunction!(hephaestus_render_node_input, m)?)?;
    m.add(
        "__all__",
        vec![
            "TIMELINE_V2_PAYLOAD_KEYS",
            "normalize_render_dispatch_url",
            "stable_snapshot_id",
            "build_timeline_v2_payload",
            "hephaestus_render_node_input",
        ],
    )?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compose_and_render_preserve_receipts_snapshot_ids_and_callback_urls() {
        Python::attach(|py| -> PyResult<()> {
            let m = PyModule::new(py, "timeline_v2_payload")?;
            install(&m)?;
            for (url, expected) in [
                ("https://x.example", "https://x.example/v1/render"),
                ("https://x.example/v1/render", "https://x.example/v1/render"),
                (
                    "https://x.example/old?q=1#x",
                    "https://x.example/v1/render?q=1#x",
                ),
                ("relative/", "relative/v1/render"),
            ] {
                assert_eq!(
                    m.call_method1("normalize_render_dispatch_url", (url,))?
                        .extract::<String>()?,
                    expected
                );
            }
            assert!(m
                .call_method1("normalize_render_dispatch_url", (py.None(),))?
                .is_none());
            let kw = PyDict::new(py);
            kw.set_item("run_id", "r")?;
            let selection = PyDict::new(py);
            selection.set_item("a", 1)?;
            let snap = PyDict::new(py);
            snap.set_item("selection", selection)?;
            kw.set_item("snapshot", &snap)?;
            assert_eq!(
                m.call_method("stable_snapshot_id", (), Some(&kw))?
                    .extract::<String>()?,
                "snap-b022cfb49eaa150cb1f1adc4"
            );
            kw.set_item("render_job_id", " job-1 ")?;
            assert_eq!(
                m.call_method("stable_snapshot_id", (), Some(&kw))?
                    .extract::<String>()?,
                "job-1"
            );
            let kw = PyDict::new(py);
            let props = PyDict::new(py);
            props.set_item("fps", 30)?;
            kw.set_item("input_props", &props)?;
            kw.set_item("snapshot_id", "s1")?;
            kw.set_item("run_id", "r1")?;
            kw.set_item("gates_approved", true)?;
            kw.set_item("approved_final_render", true)?;
            kw.set_item("callback_url", "https://studio.example/cb")?;
            let out = m.call_method("build_timeline_v2_payload", (), Some(&kw))?;
            assert!(KEYS.iter().all(|k| out.contains(*k).unwrap()));
            assert!(out.get_item("_gatesApproved")?.is_truthy()?);
            let p = out.get_item("input_props")?;
            assert!(p.get_item("_gatesApproved")?.is_truthy()?);
            assert!(
                p.get_item("snapshotId")?.eq("s1")?
                    && out.get_item("composition")?.eq("timelineV2")?
                    && out
                        .get_item("callback_url")?
                        .eq("https://studio.example/cb")?
            );
            assert!(!props.contains("snapshotId")?);
            for receipt in ["", "   ", " g3-abc "] {
                kw.set_item("approval_receipt_ref", receipt)?;
                let out = m.call_method("hephaestus_render_node_input", (), Some(&kw))?;
                let has = !receipt.trim().is_empty();
                assert!(out
                    .get_item("mode")?
                    .eq(if has { "final" } else { "preview" })?);
                assert_eq!(out.contains("approval_receipt_ref")?, has);
                if has {
                    assert!(out.get_item("approval_receipt_ref")?.eq("g3-abc")?);
                }
                assert!(
                    out.get_item("gates_approved")?.is_truthy()?
                        && out.get_item("approved_final_render")?.is_truthy()?
                        && out.get_item("render_job_id")?.eq("s1")?
                );
            }
            Ok(())
        })
        .unwrap();
    }
}
