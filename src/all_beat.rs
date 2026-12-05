use crate::{
    classes::instance_method,
    typed_fields::{field_method, imports, model_with_validators, schema, FieldMethod},
};
use pyo3::{
    exceptions::{PyTypeError, PyValueError},
    prelude::*,
    types::{PyDict, PyList, PySet, PyTuple},
};
use std::collections::HashSet;
type Obj<'p> = Bound<'p, PyAny>;
const MOD: &str = "hiob_contracts.all_beat_video";
const BAD_URL: &str = "output_url must be credential-free HTTPS with a valid host";
const SCOPE: &[&str] = &[
    "workspace_id",
    "run_id",
    "factory_revision",
    "plan_digest",
    "paid_budget_authority_digest",
    "factory_manifest_digest",
];
fn check(ok: bool, msg: impl Into<String>) -> PyResult<()> {
    if ok {
        Ok(())
    } else {
        Err(PyValueError::new_err(msg.into()))
    }
}
fn same(a: &Obj<'_>, b: &Obj<'_>, fields: &[&str]) -> PyResult<bool> {
    for k in fields {
        if !a.getattr(*k)?.eq(b.getattr(*k)?)? {
            return Ok(false);
        }
    }
    Ok(true)
}
#[pyfunction]
fn _derive_digest<'p>(value: &Obj<'p>, digest_field: &str) -> PyResult<Obj<'p>> {
    let py = value.py();
    let kwargs = PyDict::new(py);
    kwargs.set_item("exclude", PySet::new(py, [digest_field])?)?;
    py.import(MOD)?
        .call_method("canonical_contract_digest_v1", (value,), Some(&kwargs))
}
#[pyfunction]
fn _as_tuple<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    if value.is_instance_of::<PyList>() {
        value.py().get_type::<PyTuple>().call1((value,))
    } else {
        Ok(value.clone())
    }
}
#[pyfunction]
fn as_tuple<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    _as_tuple(value)
}
#[pyfunction]
fn _assert_relative_storage_key(value: &str, field: &str) -> PyResult<()> {
    check(
        !value.contains("://")
            && !value.contains(['?', '#', '\\'])
            && value.split('/').all(|v| !matches!(v, "" | "." | "..")),
        format!("{field} must be a durable relative storage key"),
    )
}
#[pyfunction]
fn _assert_reference_artifacts(artifacts: &Obj<'_>, beat_index: &Obj<'_>) -> PyResult<()> {
    let mut digests = HashSet::new();
    for art in artifacts.try_iter()? {
        let art = art?;
        _assert_relative_storage_key(
            &art.getattr("uri")?.extract::<String>()?,
            "reference artifact uri",
        )?;
        let index = art.getattr("beat_index")?;
        check(
            index.is_none() || index.eq(beat_index)?,
            "reference artifact beat_index must be absent or match request beat",
        )?;
        check(
            digests.insert(art.getattr("sha256")?.extract::<String>()?),
            "reference artifact sha256 values must be unique",
        )?;
    }
    Ok(())
}
#[pyfunction(signature=(artifact,*,beat_index,r#final=false))]
fn _assert_video_artifact(
    artifact: &Obj<'_>,
    beat_index: Option<&Obj<'_>>,
    r#final: bool,
) -> PyResult<()> {
    _assert_relative_storage_key(
        &artifact.getattr("uri")?.extract::<String>()?,
        "artifact uri",
    )?;
    check(
        artifact.getattr("kind")?.eq("video")? && artifact.getattr("mime")?.eq("video/mp4")?,
        "artifact must be a video/mp4 video",
    )?;
    let idx = artifact.getattr("beat_index")?;
    check(
        !r#final || idx.is_none(),
        "final artifact must not be bound to one beat",
    )?;
    check(
        match beat_index {
            Some(i) => idx.eq(i)?,
            None => idx.is_none(),
        },
        "artifact beat_index does not match receipt",
    )?;
    for k in ["bytes_len", "duration_ms", "width", "height"] {
        let v = artifact.getattr(k)?;
        check(
            !v.is_none() && v.gt(0)?,
            format!("artifact {k} must be positive"),
        )?;
    }
    Ok(())
}
#[pyfunction]
fn _assert_audio_artifact(artifact: &Obj<'_>) -> PyResult<()> {
    _assert_relative_storage_key(
        &artifact.getattr("uri")?.extract::<String>()?,
        "audio artifact uri",
    )?;
    let py = artifact.py();
    check(
        artifact.getattr("kind")?.eq("audio")?
            && py
                .import("re")?
                .call_method1(
                    "fullmatch",
                    (
                        r"audio/[A-Za-z0-9][A-Za-z0-9!#$&^_.+-]*",
                        artifact.getattr("mime")?,
                    ),
                )?
                .is_truthy()?,
        "audio artifact must have kind audio and an audio/* MIME",
    )?;
    for k in ["bytes_len", "duration_ms"] {
        let v = artifact.getattr(k)?;
        check(
            !v.is_none() && v.gt(0)?,
            format!("audio artifact {k} must be positive"),
        )?
    }
    check(
        artifact.getattr("width")?.is_none() && artifact.getattr("height")?.is_none(),
        "audio artifact width and height must be null",
    )?;
    check(
        !artifact.getattr("beat_index")?.is_none(),
        "audio artifact beat_index is required",
    )
}
#[pyfunction]
fn _assert_https_url(py: Python<'_>, value: &str) -> PyResult<()> {
    check(
        !value
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '\u{001c}'..='\u{001f}')),
        BAD_URL,
    )?;
    let module = py.import(MOD)?;
    let parse = || -> PyResult<_> {
        let parts = module.call_method1("urlsplit", (value,))?;
        let port = parts.getattr("port")?;
        Ok((parts, port))
    };
    let (parts, port) = parse().map_err(|e| {
        if !e.is_instance_of::<PyValueError>(py) {
            return e;
        }
        let wrapped = PyValueError::new_err(BAD_URL);
        wrapped.set_cause(py, Some(e));
        wrapped
    })?;
    let host = parts.getattr("hostname")?;
    let mut valid = false;
    if host.is_truthy()? {
        valid = match module
            .getattr("ipaddress")?
            .call_method1("ip_address", (&host,))
        {
            Ok(_) => true,
            Err(e) if e.is_instance_of::<PyValueError>(py) => {
                let h = host.extract::<String>()?;
                h.chars().count() <= 253
                    && h.trim_end_matches('.').split('.').all(|label| {
                        !label.is_empty()
                            && label.len() <= 63
                            && label
                                .as_bytes()
                                .first()
                                .is_some_and(u8::is_ascii_alphanumeric)
                            && label
                                .as_bytes()
                                .last()
                                .is_some_and(u8::is_ascii_alphanumeric)
                            && label
                                .bytes()
                                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
                    })
            }
            Err(e) => return Err(e),
        }
    }
    check(
        parts.getattr("scheme")?.eq("https")?
            && valid
            && parts.getattr("username")?.is_none()
            && parts.getattr("password")?.is_none()
            && (port.is_none() || port.ge(1)? && port.le(65535)?),
        BAD_URL,
    )
}
#[pyfunction]
fn durable_url(_cls: &Obj<'_>, value: &str) -> PyResult<String> {
    _assert_https_url(_cls.py(), value)?;
    Ok(value.to_owned())
}
#[pyfunction]
fn derive_factory_beat_manifest_idempotency_key_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    let m = py.import(MOD)?;
    let data = if value.is_instance(&m.getattr("BaseModel")?)? {
        dump(value)?
    } else {
        py.get_type::<PyDict>().call1((value,))?
    };
    let body = PyDict::new(py);
    body.set_item("purpose", "factory-beat-manifest.v1")?;
    for k in [
        "workspace_id",
        "run_id",
        "factory_revision",
        "plan_digest",
        "paid_budget_authority_digest",
        "beats",
    ] {
        body.set_item(k, data.get_item(k)?)?;
    }
    m.call_method1("canonical_contract_digest_v1", (body,))
}
fn dump<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(obj.py());
    kw.set_item("mode", "json")?;
    obj.call_method("model_dump", (), Some(&kw))
}
fn seal(obj: &Obj<'_>, field: &str, derive: &str, msg: &str) -> PyResult<()> {
    check(
        obj.getattr(field)?
            .eq(obj.py().import(MOD)?.call_method1(derive, (obj,))?)?,
        msg,
    )
}
#[pyfunction]
fn bind_references<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    _assert_reference_artifacts(
        &obj.getattr("reference_artifacts")?,
        &obj.getattr("beat_index")?,
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn bind_beats<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let beats = obj.getattr("beats")?;
    let mut nonces = HashSet::new();
    for (i, beat) in beats.try_iter()?.enumerate() {
        let beat = beat?;
        check(
            beat.getattr("beat_index")?.eq(i)?,
            "manifest beat indices must be exactly 0..N-1",
        )?;
        nonces.insert(beat.getattr("generation_nonce")?.extract::<String>()?);
    }
    check(
        nonces.len() == beats.len()?,
        "generation_nonce must be unique per beat",
    )?;
    seal(
        obj,
        "idempotency_key",
        "derive_factory_beat_manifest_idempotency_key_v1",
        "idempotency_key does not match factory beat manifest",
    )?;
    seal(
        obj,
        "manifest_digest",
        "derive_factory_beat_manifest_digest_v1",
        "manifest_digest does not match factory beat manifest",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn bind_request<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    bind_references(obj)?;
    seal(
        obj,
        "request_digest",
        "derive_beat_video_request_digest_v1",
        "request_digest does not match beat video request",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn bind_success<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let art = obj.getattr("artifact")?;
    _assert_video_artifact(&art, Some(&obj.getattr("beat_index")?), false)?;
    check(
        same(&art, obj, &["duration_ms", "width", "height"])?,
        "artifact dimensions or duration do not match request",
    )?;
    seal(
        obj,
        "receipt_digest",
        "derive_beat_video_receipt_digest_v1",
        "receipt_digest does not match beat video receipt",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn binds_request(obj: &Obj<'_>, request: &Obj<'_>) -> PyResult<bool> {
    Ok(same(obj, request, SCOPE)?
        && same(
            obj,
            request,
            &[
                "beat_index",
                "generation_nonce",
                "request_digest",
                "duration_ms",
                "fps",
                "width",
                "height",
                "provider",
                "model",
            ],
        )?)
}
#[pyfunction]
fn bind_set<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let receipts = obj.getattr("video_receipts")?;
    let msg = "video receipts must cover exactly 0..N-1";
    check(
        obj.getattr("expected_beat_count")?.eq(receipts.len()?)?,
        msg,
    )?;
    for (i, r) in receipts.try_iter()?.enumerate() {
        check(r?.getattr("beat_index")?.eq(i)?, msg)?;
    }
    let mut rd = HashSet::new();
    let mut ad = HashSet::new();
    for item in receipts.try_iter()? {
        let item = item?;
        check(
            same(&item, obj, SCOPE)?,
            "video receipt scope or digest does not match set",
        )?;
        check(
            rd.insert(item.getattr("receipt_digest")?.extract::<String>()?),
            "video receipt digests must be unique",
        )?;
        check(
            ad.insert(
                item.getattr("artifact")?
                    .getattr("sha256")?
                    .extract::<String>()?,
            ),
            "video artifact digests must be unique",
        )?;
    }
    seal(
        obj,
        "receipt_digest",
        "derive_beat_artifact_set_receipt_digest_v1",
        "receipt_digest does not match beat artifact set",
    )?;
    Ok(obj.clone())
}
fn attrs<'p>(items: &Obj<'p>, field: &str) -> PyResult<Obj<'p>> {
    let values = items
        .try_iter()?
        .map(|x| x?.getattr(field))
        .collect::<PyResult<Vec<_>>>()?;
    Ok(PyTuple::new(items.py(), values)?.into_any())
}
#[pyfunction]
fn bind_fan_in<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let receipt = obj.getattr("beat_artifact_set_receipt")?;
    check(
        same(&receipt, obj, SCOPE)?,
        "beat artifact set scope or digest does not match fan-in",
    )?;
    check(
        obj.getattr("video_artifacts")?
            .eq(attrs(&receipt.getattr("video_receipts")?, "artifact")?)?,
        "video_artifacts must exactly match ordered video receipts",
    )?;
    seal(
        obj,
        "manifest_digest",
        "derive_atropos_fan_in_manifest_digest_v2",
        "manifest_digest does not match Atropos fan-in",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn bind_audio_mix<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    bind_fan_in(obj)?;
    let audio = obj.getattr("audio_artifacts")?;
    let msg = "audio_artifacts must uniquely match ordered video artifact beats";
    let py = obj.py();
    let dumped = PyList::empty(py);
    for a in audio.try_iter()? {
        let a = a?;
        _assert_audio_artifact(&a)?;
        dumped.append(dump(&a)?)?;
    }
    check(
        attrs(&audio, "beat_index")?.eq(attrs(&obj.getattr("video_artifacts")?, "beat_index")?)?,
        msg,
    )?;
    for k in ["beat_index", "artifact_id", "sha256", "uri"] {
        let values = attrs(&audio, k)?;
        check(
            py.get_type::<PySet>().call1((&values,))?.len()? == audio.len()?,
            msg,
        )?;
    }
    let kw = PyDict::new(py);
    kw.set_item("audio_artifacts", dumped)?;
    check(
        obj.getattr("audio_mix_digest")?.eq(py
            .import(MOD)?
            .call_method1("canonical_contract_digest_v1", (kw,))?)?,
        "audio_mix_digest must exactly bind ordered audio_artifacts",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn bind_final<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    _assert_video_artifact(&obj.getattr("output_artifact")?, None, true)?;
    seal(
        obj,
        "receipt_digest",
        "derive_hephaestus_final_render_receipt_digest_v2",
        "receipt_digest does not match final render receipt",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn bind_terminal<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let render = obj.getattr("final_render_receipt")?;
    check(
        same(
            &render,
            obj,
            &["workspace_id", "run_id", "factory_revision"],
        )?,
        "final render receipt scope does not match factory",
    )?;
    for k in ["fan_in_manifest_digest", "output_url"] {
        check(
            render.getattr(k)?.eq(obj.getattr(k)?)?,
            format!("{k} does not match final render receipt"),
        )?;
    }
    check(
        render
            .getattr("output_artifact")?
            .getattr("sha256")?
            .eq(obj.getattr("output_sha256")?)?,
        "output_sha256 does not match final render artifact",
    )?;
    seal(
        obj,
        "receipt_digest",
        "derive_reels_factory_receipt_digest_v2",
        "receipt_digest does not match reels factory receipt",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn factory_beat_manifest_structurally_binds_paid_authority_v1(
    manifest: &Obj<'_>,
    authority: &Obj<'_>,
) -> PyResult<bool> {
    Ok(same(
        manifest,
        authority,
        &["workspace_id", "run_id", "factory_revision"],
    )? && authority
        .getattr("all_beat_count")?
        .eq(manifest.getattr("beats")?.len()?)?
        && manifest
            .getattr("paid_budget_authority_digest")?
            .eq(authority.getattr("authority_digest")?)?)
}
#[pyfunction]
fn factory_beat_manifest_binds_paid_authority_v1(
    manifest: &Obj<'_>,
    authority: &Obj<'_>,
) -> PyResult<bool> {
    let py = authority.py();
    match py.import(MOD)?.call_method1(
        "_unwrap_verified_factory_paid_budget_authority_v1",
        (authority,),
    ) {
        Ok(parsed) => factory_beat_manifest_structurally_binds_paid_authority_v1(manifest, &parsed),
        Err(e) if e.is_instance_of::<PyTypeError>(py) => Ok(false),
        Err(e) => Err(e),
    }
}
#[pyfunction]
fn require_factory_beat_manifest_paid_authority_v1<'p>(
    manifest: &Obj<'p>,
    authority: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let parsed = authority.py().import(MOD)?.call_method1(
        "_unwrap_verified_factory_paid_budget_authority_v1",
        (authority,),
    )?;
    check(
        factory_beat_manifest_structurally_binds_paid_authority_v1(manifest, &parsed)?,
        "verified paid authority does not bind factory manifest",
    )?;
    Ok(authority.clone())
}
#[pyfunction]
fn beat_video_request_binds_manifest_v1(request: &Obj<'_>, manifest: &Obj<'_>) -> PyResult<bool> {
    let beats = manifest.getattr("beats")?;
    let idx = request.getattr("beat_index")?;
    if idx.lt(0)? || idx.ge(beats.len()?)? {
        return Ok(false);
    }
    let beat = beats.get_item(idx)?;
    Ok(same(request, manifest, &SCOPE[..5])?
        && request
            .getattr("factory_manifest_digest")?
            .eq(manifest.getattr("manifest_digest")?)?
        && same(
            request,
            &beat,
            &[
                "generation_nonce",
                "prompt",
                "duration_ms",
                "fps",
                "width",
                "height",
                "reference_artifacts",
                "provider",
                "model",
            ],
        )?)
}
#[pyfunction]
fn reels_factory_receipt_binds_chain_v2(
    factory: &Obj<'_>,
    manifest: &Obj<'_>,
    artifact_set: &Obj<'_>,
    fan_in: &Obj<'_>,
) -> PyResult<bool> {
    Ok(same(factory, manifest, &SCOPE[..5])?
        && factory
            .getattr("factory_manifest_digest")?
            .eq(manifest.getattr("manifest_digest")?)?
        && same(factory, artifact_set, SCOPE)?
        && same(factory, fan_in, SCOPE)?
        && factory
            .getattr("beat_artifact_set_receipt_digest")?
            .eq(artifact_set.getattr("receipt_digest")?)?
        && fan_in
            .getattr("beat_artifact_set_receipt")?
            .eq(artifact_set)?
        && factory
            .getattr("fan_in_manifest_digest")?
            .eq(fan_in.getattr("manifest_digest")?)?
        && factory
            .getattr("final_render_receipt")?
            .getattr("fan_in_manifest_digest")?
            .eq(fan_in.getattr("manifest_digest")?)?)
}
#[pyfunction]
fn derive_factory_beat_manifest_digest_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    _derive_digest(value, "manifest_digest")
}
#[pyfunction]
fn derive_beat_video_request_digest_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    _derive_digest(value, "request_digest")
}
#[pyfunction]
fn derive_beat_video_receipt_digest_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    _derive_digest(value, "receipt_digest")
}
#[pyfunction]
fn derive_beat_artifact_set_receipt_digest_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    _derive_digest(value, "receipt_digest")
}
#[pyfunction]
fn derive_atropos_fan_in_manifest_digest_v2<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    _derive_digest(value, "manifest_digest")
}
#[pyfunction]
fn derive_atropos_fan_in_manifest_digest_v3<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    _derive_digest(value, "manifest_digest")
}
#[pyfunction]
fn derive_hephaestus_final_render_receipt_digest_v2<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    _derive_digest(value, "receipt_digest")
}
#[pyfunction]
fn derive_reels_factory_receipt_digest_v2<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    _derive_digest(value, "receipt_digest")
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    imports(m, "typing", &["Annotated", "Any", "Literal", "Mapping"])?;
    imports(m, "urllib.parse", &["urlsplit"])?;
    imports(
        m,
        "pydantic",
        &["BaseModel", "Field", "field_validator", "model_validator"],
    )?;
    imports(
        m,
        "hiob_contracts.ares_script_revision_v1",
        &[
            "DigestStr",
            "NonBlankStr",
            "UtcTimestamp",
            "UuidStr",
            "_FROZEN_STRICT",
            "canonical_contract_digest_v1",
        ],
    )?;
    imports(
        m,
        "hiob_contracts.factory_paid_budget_authority_v1",
        &[
            "FactoryPaidBudgetAuthorityV1",
            "VerifiedFactoryPaidBudgetAuthorityV1",
            "_unwrap_verified_factory_paid_budget_authority_v1",
        ],
    )?;
    m.add_function(wrap_pyfunction!(_derive_digest, m)?)?;
    m.add_function(wrap_pyfunction!(_as_tuple, m)?)?;
    m.add_function(wrap_pyfunction!(_assert_relative_storage_key, m)?)?;
    m.add_function(wrap_pyfunction!(_assert_reference_artifacts, m)?)?;
    m.add_function(wrap_pyfunction!(_assert_video_artifact, m)?)?;
    m.add_function(wrap_pyfunction!(_assert_audio_artifact, m)?)?;
    m.add_function(wrap_pyfunction!(_assert_https_url, m)?)?;
    m.add_function(wrap_pyfunction!(derive_factory_beat_manifest_digest_v1, m)?)?;
    m.add_function(wrap_pyfunction!(
        derive_factory_beat_manifest_idempotency_key_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(derive_beat_video_request_digest_v1, m)?)?;
    m.add_function(wrap_pyfunction!(derive_beat_video_receipt_digest_v1, m)?)?;
    m.add_function(wrap_pyfunction!(
        derive_beat_artifact_set_receipt_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_atropos_fan_in_manifest_digest_v2,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_atropos_fan_in_manifest_digest_v3,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_hephaestus_final_render_receipt_digest_v2,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(derive_reels_factory_receipt_digest_v2, m)?)?;
    m.add_function(wrap_pyfunction!(
        factory_beat_manifest_structurally_binds_paid_authority_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        factory_beat_manifest_binds_paid_authority_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        require_factory_beat_manifest_paid_authority_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(beat_video_request_binds_manifest_v1, m)?)?;
    m.add_function(wrap_pyfunction!(reels_factory_receipt_binds_chain_v2, m)?)?;
    for k in ["ipaddress", "re"] {
        m.add(k, m.py().import(k)?)?;
    }
    m.add("_INVALID_OUTPUT_URL", BAD_URL)?;
    let raw = include_str!("schema/all_beat_video.json");
    let specs = schema(m, raw)?;
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "StrictAllBeatArtifactRefV1",
            &validators,
            "_tuple_fields",
            &[
                "source_output_digests",
                "edge_receipt_digests",
                "provenance_refs",
                "consent_refs",
            ],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(as_tuple, m)?,
        )?;
        model_with_validators(m, &specs, "StrictAllBeatArtifactRefV1", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "FactoryBeatSpecV1",
            &validators,
            "_reference_tuple",
            &["reference_artifacts"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(as_tuple, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "FactoryBeatSpecV1",
            Some((
                "_bind_references_to_beat",
                wrap_pyfunction!(bind_references, m)?,
            )),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "FactoryBeatManifestV1",
            &validators,
            "_beats_tuple",
            &["beats"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(as_tuple, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "FactoryBeatManifestV1",
            Some(("_bind_all_beats", wrap_pyfunction!(bind_beats, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "BeatVideoRequestV1",
            &validators,
            "_reference_tuple",
            &["reference_artifacts"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(as_tuple, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "BeatVideoRequestV1",
            Some(("_bind_request", wrap_pyfunction!(bind_request, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "BeatVideoReceiptV1",
            Some(("_bind_success_artifact", wrap_pyfunction!(bind_success, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "BeatArtifactSetReceiptV1",
            &validators,
            "_receipts_tuple",
            &["video_receipts"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(as_tuple, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "BeatArtifactSetReceiptV1",
            Some(("_bind_complete_set", wrap_pyfunction!(bind_set, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "AtroposFanInManifestV2",
            &validators,
            "_artifacts_tuple",
            &["video_artifacts"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(as_tuple, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "AtroposFanInManifestV2",
            Some(("_bind_fan_in", wrap_pyfunction!(bind_fan_in, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "AtroposFanInManifestV3",
            &validators,
            "_audio_tuple",
            &["audio_artifacts"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(as_tuple, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "AtroposFanInManifestV3",
            Some(("_bind_fan_in", wrap_pyfunction!(bind_audio_mix, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "HephaestusFinalRenderReceiptV2",
            &validators,
            "_durable_output_url",
            &["output_url"],
            FieldMethod::Validate("after"),
            wrap_pyfunction!(durable_url, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "HephaestusFinalRenderReceiptV2",
            Some(("_bind_final_render", wrap_pyfunction!(bind_final, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "ReelsFactoryReceiptV2",
            &validators,
            "_durable_output_url",
            &["output_url"],
            FieldMethod::Validate("after"),
            wrap_pyfunction!(durable_url, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "ReelsFactoryReceiptV2",
            Some((
                "_bind_terminal_success",
                wrap_pyfunction!(bind_terminal, m)?,
            )),
            &validators,
        )?;
    }
    m.getattr("BeatVideoReceiptV1")?.setattr(
        "binds_request",
        instance_method(
            m,
            "BeatVideoReceiptV1",
            "binds_request",
            wrap_pyfunction!(binds_request, m)?.into_any(),
        )?,
    )?;
    crate::typed_fields::finish_exports(m, raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_ordered_chain_and_verified_budget() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(MOD)?;
            crate::model_cases::check(&m, include_str!("../tests/native/all-beat-models.json"))?;
            let json = py.import("json")?;
            let fixtures =
                json.call_method1("loads", (include_str!("../tests/native/all-beat.json"),))?;
            let parse = |key: &str, name: &str| {
                m.getattr(name)?
                    .call_method1("model_validate", (fixtures.get_item(key)?,))
            };
            let manifest = parse("manifest", "FactoryBeatManifestV1")?;
            let request = parse("request", "BeatVideoRequestV1")?;
            assert!(beat_video_request_binds_manifest_v1(&request, &manifest)?);
            let opts = PyDict::new(py);
            let update = PyDict::new(py);
            update.set_item("beat_index", -1)?;
            opts.set_item("update", update)?;
            let invalid = request.call_method("model_copy", (), Some(&opts))?;
            assert!(!beat_video_request_binds_manifest_v1(&invalid, &manifest)?);
            let video = parse("video_receipt", "BeatVideoReceiptV1")?;
            assert!(video
                .call_method1("binds_request", (&request,))?
                .is_truthy()?);
            let factory = parse("factory_receipt", "ReelsFactoryReceiptV2")?;
            let set = parse("artifact_set", "BeatArtifactSetReceiptV1")?;
            let fan = parse("fan_in_v3", "AtroposFanInManifestV3")?;
            let old = parse("fan_in_v2", "AtroposFanInManifestV2")?;
            assert!(reels_factory_receipt_binds_chain_v2(
                &factory, &manifest, &set, &fan
            )?);
            assert!(!reels_factory_receipt_binds_chain_v2(
                &factory, &manifest, &set, &old
            )?);
            let sealed = json.call_method1(
                "loads",
                (include_str!("../tests/native/paid-approval.json"),),
            )?;
            let paid = py.import("hiob_contracts.factory_paid_budget_authority_v1")?;
            let receipt = paid
                .getattr("FactoryPaidBudgetApprovalReceiptV1")?
                .call_method1("model_validate", (sealed.get_item("receipt")?,))?;
            let resolver = py.import("unittest.mock")?.getattr("Mock")?.call0()?;
            resolver
                .getattr("is_current_approval")?
                .setattr("return_value", true)?;
            let args = PyDict::new(py);
            args.set_item("at_utc", "2026-08-01T08:00:00Z")?;
            args.set_item("resolver", resolver)?;
            args.set_item("approval_receipt", receipt)?;
            let token = paid.getattr("FactoryPaidBudgetAuthorityV1")?.call_method(
                "from_verified",
                (sealed.get_item("authority")?,),
                Some(&args),
            )?;
            let auth = token.getattr("authority")?;
            let scope = PyDict::new(py);
            for k in ["workspace_id", "run_id", "factory_revision"] {
                scope.set_item(k, auth.getattr(k)?)?;
            }
            scope.set_item(
                "beats",
                vec![0; auth.getattr("all_beat_count")?.extract::<usize>()?],
            )?;
            scope.set_item(
                "paid_budget_authority_digest",
                auth.getattr("authority_digest")?,
            )?;
            let candidate = py
                .import("types")?
                .getattr("SimpleNamespace")?
                .call((), Some(&scope))?;
            assert!(
                require_factory_beat_manifest_paid_authority_v1(&candidate, &token)?.is(&token)
            );
            candidate.setattr("beats", PyList::empty(py))?;
            assert!(require_factory_beat_manifest_paid_authority_v1(&candidate, &token).is_err());
            assert!(require_factory_beat_manifest_paid_authority_v1(&candidate, &auth).is_err());
            Ok(())
        })
        .unwrap()
    }
}
