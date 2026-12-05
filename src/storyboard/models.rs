use crate::typed_fields::{field_method, model_with_validators, FieldMethod};
use pyo3::{
    exceptions::PyValueError,
    prelude::*,
    types::{PyDict, PyList, PyModule},
};
type Obj<'p> = Bound<'p, PyAny>;
const MOD: &str = "hiob_contracts.storyboard_two_stage_v1";
fn check(ok: bool, message: &str) -> PyResult<()> {
    if ok {
        Ok(())
    } else {
        Err(PyValueError::new_err(message.to_owned()))
    }
}
#[pyfunction]
fn _assert_storage_key(value: &Obj<'_>) -> PyResult<()> {
    let py = value.py();
    let lowered = value.call_method0("lower")?;
    let bad = !value.is_truthy()?
        || !value.eq(value.call_method0("strip")?)?
        || py
            .import(MOD)?
            .call_method1("starts_with_forbidden_artifact_reference", (lowered,))?
            .is_truthy()?
        || value.call_method1("startswith", ("/",))?.is_truthy()?
        || value.contains("\\")?
        || value.contains("?")?
        || value.contains("#")?
        || value.contains("%")?;
    check(
        !bad,
        "storage_key must be a relative credential-free storage key",
    )?;
    let path = py
        .import("pathlib")?
        .call_method1("PurePosixPath", (value,))?;
    let parts = path.getattr("parts")?;
    check(
        !parts.contains("")? && !parts.contains(".")? && !parts.contains("..")?,
        "storage_key must not contain empty or traversal segments",
    )?;
    check(
        path.call_method0("as_posix")?.eq(value)?,
        "storage_key must use canonical POSIX form",
    )
}
#[pyfunction]
fn _assert_opaque_artifact_id(value: &Obj<'_>) -> PyResult<()> {
    check(
        value.eq(value.call_method0("strip")?)?
            && !value
                .py()
                .import(MOD)?
                .call_method1("starts_with_forbidden_artifact_reference", (value,))?
                .is_truthy()?,
        "artifact_id must be opaque, not a URL",
    )
}
#[pyfunction]
fn storage<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    _assert_storage_key(value)?;
    Ok(value.clone())
}
#[pyfunction]
fn opaque<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    _assert_opaque_artifact_id(value)?;
    Ok(value.clone())
}
#[pyfunction]
fn tuple_fields<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    if value.is_instance_of::<PyList>() {
        value
            .py()
            .import("builtins")?
            .call_method1("tuple", (value,))
    } else {
        Ok(value.clone())
    }
}
#[pyfunction]
fn reference_owner<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let kind = obj.getattr("ref_kind")?;
    let owner = obj.getattr("owner")?;
    check(
        !kind.eq("character")? || owner.eq("parzifal")?,
        "character references must be owned by parzifal",
    )?;
    check(
        (!kind.eq("product")? && !kind.eq("evidence")?) || owner.eq("artemis")?,
        "product/evidence references must be owned by artemis",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn binary_digest<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(
        obj.getattr("artifact_digest")?.eq(obj.getattr("sha256")?)?,
        "artifact_digest must equal sha256",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn _exclude_none(value: &Obj<'_>) -> bool {
    value.is_none()
}
fn sealed<'p>(obj: &Obj<'p>, field: &str, name: &str, message: &str) -> PyResult<Obj<'p>> {
    check(
        obj.getattr(field)?
            .eq(obj.py().import(MOD)?.call_method1(name, (obj,))?)?,
        message,
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn card<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    sealed(
        obj,
        "card_digest",
        "derive_storyboard_card_digest_v1",
        "card_digest does not match storyboard card",
    )
}
#[pyfunction]
fn scene<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let indices = obj.getattr("source_beat_indices")?;
    let unique = obj
        .py()
        .import("builtins")?
        .call_method1("set", (&indices,))?;
    check(
        unique.len()? == indices.len()?,
        "scene source beat indices must be unique",
    )?;
    sealed(
        obj,
        "scene_digest",
        "derive_storyboard_scene_digest_v1",
        "scene_digest does not match storyboard scene",
    )
}
#[pyfunction]
fn projection<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    sealed(
        obj,
        "projection_digest",
        "derive_storyboard_beat_scene_video_projection_digest_v1",
        "projection_digest does not match beat scene projection",
    )
}
#[pyfunction]
fn projected_summary<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    sealed(
        obj,
        "projection_digest",
        "derive_storyboard_beat_scene_projection_summary_digest_v1",
        "projection_digest does not match safe scene projection",
    )
}
#[pyfunction]
fn caption<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    sealed(
        obj,
        "caption_digest",
        "derive_storyboard_beat_caption_digest_v1",
        "caption_digest does not match beat caption",
    )
}
#[pyfunction]
fn _native_storyboard_model<'p>(m: &Bound<'p, PyModule>, name: &str) -> PyResult<Obj<'p>> {
    let specs = m
        .py()
        .import("json")?
        .call_method1(
            "loads",
            (include_str!("../schema/storyboard_two_stage_v1.json"),),
        )?
        .get_item("classes")?;
    let rules = PyDict::new(m.py());
    let after = match name {
        "StoryboardImageReferenceSnapshotV1" => {
            field_method(
                m,
                name,
                &rules,
                "_credential_free_storage_key",
                &["storage_key"],
                FieldMethod::Validate("after"),
                wrap_pyfunction!(storage, m)?,
            )?;
            Some((
                "_bind_reference_owner",
                wrap_pyfunction!(reference_owner, m)?,
            ))
        }
        "StoryboardImagePlannedReferenceV1" => None,
        "StoryboardImageArtifactRefV1" => {
            field_method(
                m,
                name,
                &rules,
                "_opaque_artifact_id",
                &["artifact_id"],
                FieldMethod::Validate("after"),
                wrap_pyfunction!(opaque, m)?,
            )?;
            field_method(
                m,
                name,
                &rules,
                "_relative_storage_key",
                &["storage_key"],
                FieldMethod::Validate("after"),
                wrap_pyfunction!(storage, m)?,
            )?;
            Some(("_bind_binary_digest", wrap_pyfunction!(binary_digest, m)?))
        }
        "StoryboardSelectedArtifactV1" => {
            field_method(
                m,
                name,
                &rules,
                "_opaque_artifact_id",
                &["artifact_id"],
                FieldMethod::Validate("after"),
                wrap_pyfunction!(opaque, m)?,
            )?;
            None
        }
        "StoryboardCardV1" => Some(("_bind_card_digest", wrap_pyfunction!(card, m)?)),
        "StoryboardSceneV1" => {
            field_method(
                m,
                name,
                &rules,
                "_source_indices_tuple",
                &["source_beat_indices"],
                FieldMethod::Validate("before"),
                wrap_pyfunction!(tuple_fields, m)?,
            )?;
            Some(("_bind_scene_digest", wrap_pyfunction!(scene, m)?))
        }
        "StoryboardSceneVideoAnchorV1" => None,
        "StoryboardSceneVideoArtifactRefV1" => {
            field_method(
                m,
                name,
                &rules,
                "_opaque_artifact_id",
                &["artifact_id"],
                FieldMethod::Validate("after"),
                wrap_pyfunction!(opaque, m)?,
            )?;
            field_method(
                m,
                name,
                &rules,
                "_relative_storage_key",
                &["storage_key"],
                FieldMethod::Validate("after"),
                wrap_pyfunction!(storage, m)?,
            )?;
            Some(("_bind_binary_digest", wrap_pyfunction!(binary_digest, m)?))
        }
        "StoryboardBeatSceneVideoProjectionV1" => {
            field_method(
                m,
                name,
                &rules,
                "_opaque_video_artifact_id",
                &["video_artifact_id"],
                FieldMethod::Validate("after"),
                wrap_pyfunction!(opaque, m)?,
            )?;
            Some(("_bind_projection_digest", wrap_pyfunction!(projection, m)?))
        }
        "StoryboardBeatSceneProjectionSummaryV1" => Some((
            "_bind_projection_digest",
            wrap_pyfunction!(projected_summary, m)?,
        )),
        "StoryboardBeatCaptionV1" => Some(("_bind_caption_digest", wrap_pyfunction!(caption, m)?)),
        "FactoryPaidCallCardinalityV2" => None,
        "FactoryCostOperationV1" => None,
        "FactoryStoryboardDraftCostPolicyV1" => None,
        "FactoryStoryboardRegenCostPolicyV1" => None,
        "FactoryFinalProductionCostPolicyV1" => None,
        "FactoryCostPurposePoliciesV1" => None,
        "ReelsFactoryProviderAttemptsV3" => None,
        "ReelsFactoryProviderReplaysV3" => None,
        _ => return Err(PyValueError::new_err("unknown storyboard model")),
    };
    model_with_validators(m, &specs, name, after, &rules)
}
pub(super) fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(_assert_storage_key, m)?)?;
    m.add_function(wrap_pyfunction!(_assert_opaque_artifact_id, m)?)?;
    m.add_function(wrap_pyfunction!(_exclude_none, m)?)?;
    m.add_function(wrap_pyfunction!(_native_storyboard_model, m)?)?;
    Ok(())
}
