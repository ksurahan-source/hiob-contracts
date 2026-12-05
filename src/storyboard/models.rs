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
        "ReelsFactoryFailureReceiptV3" => Some(("_bind_failure", wrap_pyfunction!(failure, m)?)),
        "ReelsFactoryProgressReceiptV3" => Some(("_bind_progress", wrap_pyfunction!(progress, m)?)),
        "FactoryCostOperationsV1" => {
            Some(("_bind_pricing_identities", wrap_pyfunction!(pricing, m)?))
        }
        "FactoryPaidBudgetAuthorityV2" => {
            field_method(
                m,
                name,
                &rules,
                "_indices_tuple",
                &["image_source_beat_indices"],
                FieldMethod::Validate("before"),
                wrap_pyfunction!(tuple_fields, m)?,
            )?;
            Some(("_bind_exact_phase", wrap_pyfunction!(authority, m)?))
        }
        "AthenaFramePlanReceiptV1" => {
            field_method(
                m,
                name,
                &rules,
                "_plans_tuple",
                &["frame_plans"],
                FieldMethod::Validate("before"),
                wrap_pyfunction!(tuple_fields, m)?,
            )?;
            Some((
                "_bind_complete_receipt",
                wrap_pyfunction!(athena_receipt, m)?,
            ))
        }
        "StoryboardImageFramePlanV1" => {
            field_method(
                m,
                name,
                &rules,
                "_refs_tuple",
                &["ordered_refs"],
                FieldMethod::Validate("before"),
                wrap_pyfunction!(tuple_fields, m)?,
            )?;
            Some(("_bind_legacy_frame_plan", wrap_pyfunction!(frame_plan, m)?))
        }
        "FactoryCostProfileV1" => Some(("_bind_profile", wrap_pyfunction!(cost_profile, m)?)),
        "FactoryPaidBudgetApprovalReceiptV2" => {
            field_method(
                m,
                name,
                &rules,
                "_indices_tuple",
                &["image_source_beat_indices"],
                FieldMethod::Validate("before"),
                wrap_pyfunction!(tuple_fields, m)?,
            )?;
            Some(("_bind_receipt", wrap_pyfunction!(budget_receipt, m)?))
        }
        "StoryboardApprovalReceiptV1" => {
            Some(("_bind_receipt", wrap_pyfunction!(board_approval, m)?))
        }
        "StoryboardDraftV1" => {
            field_method(
                m,
                name,
                &rules,
                "_cards_tuple",
                &["cards"],
                FieldMethod::Validate("before"),
                wrap_pyfunction!(tuple_fields, m)?,
            )?;
            Some(("_bind_draft", wrap_pyfunction!(draft, m)?))
        }
        "ReelsFactoryCompletionSummaryV3" => {
            field_method(
                m,
                name,
                &rules,
                "_durable_output_url",
                &["output_url"],
                FieldMethod::Validate("after"),
                wrap_pyfunction!(durable_url, m)?,
            )?;
            Some((
                "_bind_summary_digest",
                wrap_pyfunction!(completion_digest, m)?,
            ))
        }
        "StoryboardSceneVideoSetSummaryV1" => {
            field_method(
                m,
                name,
                &rules,
                "_projections_tuple",
                &["beat_projections"],
                FieldMethod::Validate("before"),
                wrap_pyfunction!(tuple_fields, m)?,
            )?;
            Some((
                "_bind_safe_projection",
                wrap_pyfunction!(safe_projections, m)?,
            ))
        }
        "StoryboardSceneVideoReceiptV1" => {
            field_method(
                m,
                name,
                &rules,
                "_opaque_provider_job_id",
                &["provider_job_id"],
                FieldMethod::Validate("after"),
                wrap_pyfunction!(opaque, m)?,
            )?;
            Some(("_bind_receipt_digest", wrap_pyfunction!(scene_result, m)?))
        }
        "StoryboardImageProviderReceiptV1" => {
            field_method(
                m,
                name,
                &rules,
                "_relative_storage_key",
                &["storage_key"],
                FieldMethod::Validate("after"),
                wrap_pyfunction!(storage, m)?,
            )?;
            Some(("_bind_result", wrap_pyfunction!(image_result, m)?))
        }
        "ReelsFactoryReceiptV3" => {
            field_method(
                m,
                name,
                &rules,
                "_durable_output_url",
                &["output_url"],
                FieldMethod::Validate("after"),
                wrap_pyfunction!(durable_url, m)?,
            )?;
            Some((
                "_bind_terminal_success",
                wrap_pyfunction!(terminal_factory, m)?,
            ))
        }
        "StoryboardSceneFanInManifestV1" => {
            field_method(
                m,
                name,
                &rules,
                "_audio_tuple",
                &["audio_artifacts", "captions"],
                FieldMethod::Validate("before"),
                wrap_pyfunction!(tuple_fields, m)?,
            )?;
            Some(("_bind_fan_in", wrap_pyfunction!(fan_in, m)?))
        }
        "StoryboardSceneVideoSetReceiptV1" => {
            field_method(
                m,
                name,
                &rules,
                "_tuple_fields",
                &["scene_video_receipts", "beat_projections"],
                FieldMethod::Validate("before"),
                wrap_pyfunction!(tuple_fields, m)?,
            )?;
            Some((
                "_bind_complete_scene_video_set",
                wrap_pyfunction!(scene_set, m)?,
            ))
        }
        "FactoryPaidBudgetResolutionV2" => {
            Some(("_bind_resolution", wrap_pyfunction!(resolution, m)?))
        }
        "StoryboardExecutionManifestV1" => {
            field_method(
                m,
                name,
                &rules,
                "_tuple_fields",
                &["cards", "images", "scenes"],
                FieldMethod::Validate("before"),
                wrap_pyfunction!(tuple_fields, m)?,
            )?;
            Some((
                "_bind_resolved_selections",
                wrap_pyfunction!(execution_manifest, m)?,
            ))
        }
        "FactoryPaidOperationHistoricalEvidenceV2" => Some((
            "_bind_completed_paid_operation",
            wrap_pyfunction!(history_bind_completed_paid_operation, m)?,
        )),
        "StoryboardSceneVideoRequestV1" => Some((
            "_bind_request_identity",
            wrap_pyfunction!(scene_request, m)?,
        )),
        "StoryboardImageProviderRequestV1" => {
            field_method(
                m,
                name,
                &rules,
                "_relative_expected_storage_key",
                &["expected_storage_key"],
                FieldMethod::Validate("after"),
                wrap_pyfunction!(storage, m)?,
            )?;
            Some(("_bind_request", wrap_pyfunction!(image_request, m)?))
        }
        "StoryboardImageSetReceiptV1" => {
            field_method(
                m,
                name,
                &rules,
                "_images_tuple",
                &["paid_source_beat_indices", "images", "provider_receipts"],
                FieldMethod::Validate("before"),
                wrap_pyfunction!(tuple_fields, m)?,
            )?;
            Some(("_bind_complete_unique_set", wrap_pyfunction!(image_set, m)?))
        }
        _ => return Err(PyValueError::new_err("unknown storyboard model")),
    };
    let cls = model_with_validators(m, &specs, name, after, &rules)?;
    if name == "ReelsFactoryFailureReceiptV3" {
        cls.setattr(
            "structurally_binds",
            crate::classes::instance_method(
                m,
                name,
                "structurally_binds",
                wrap_pyfunction!(structurally_binds, m)?.into_any(),
            )?,
        )?;
    }
    if name == "ReelsFactoryProgressReceiptV3" {
        cls.setattr(
            "structurally_binds",
            crate::classes::instance_method(
                m,
                name,
                "structurally_binds",
                wrap_pyfunction!(structurally_binds, m)?.into_any(),
            )?,
        )?;
    }
    if name == "FactoryCostProfileV1" {
        cls.setattr(
            "is_valid_at",
            crate::classes::instance_method(
                m,
                name,
                "is_valid_at",
                wrap_pyfunction!(valid_at, m)?.into_any(),
            )?,
        )?;
    }
    if name == "FactoryCostProfileV1" {
        cls.setattr(
            "worst_case_cost_microunits",
            crate::classes::instance_method(
                m,
                name,
                "worst_case_cost_microunits",
                wrap_pyfunction!(worst_case_cost_microunits, m)?.into_any(),
            )?,
        )?;
    }
    if name == "FactoryPaidBudgetApprovalReceiptV2" {
        cls.setattr(
            "structurally_binds",
            crate::classes::instance_method(
                m,
                name,
                "structurally_binds",
                wrap_pyfunction!(budget_binds, m)?.into_any(),
            )?,
        )?;
    }
    if name == "FactoryPaidBudgetApprovalReceiptV2" {
        cls.setattr(
            "authorizes",
            crate::classes::instance_method(
                m,
                name,
                "authorizes",
                wrap_pyfunction!(authorizes, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardApprovalReceiptV1" {
        cls.setattr(
            "binds",
            crate::classes::instance_method(
                m,
                name,
                "binds",
                wrap_pyfunction!(board_binds, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardDraftV1" {
        cls.setattr(
            "binds_image_set",
            crate::classes::instance_method(
                m,
                name,
                "binds_image_set",
                wrap_pyfunction!(binds_image_set, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardDraftV1" {
        cls.setattr(
            "is_valid_successor_of",
            crate::classes::instance_method(
                m,
                name,
                "is_valid_successor_of",
                wrap_pyfunction!(successor, m)?.into_any(),
            )?,
        )?;
    }
    if name == "ReelsFactoryCompletionSummaryV3" {
        cls.setattr(
            "from_receipt",
            m.py().import("builtins")?.call_method1(
                "classmethod",
                (crate::classes::instance_method(
                    m,
                    name,
                    "from_receipt",
                    wrap_pyfunction!(factory_summary, m)?.into_any(),
                )?,),
            )?,
        )?;
    }
    if name == "ReelsFactoryCompletionSummaryV3" {
        cls.setattr(
            "binds",
            crate::classes::instance_method(
                m,
                name,
                "binds",
                wrap_pyfunction!(binds_factory_summary, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardSceneVideoSetSummaryV1" {
        cls.setattr(
            "from_receipt",
            m.py().import("builtins")?.call_method1(
                "classmethod",
                (crate::classes::instance_method(
                    m,
                    name,
                    "from_receipt",
                    wrap_pyfunction!(scene_summary, m)?.into_any(),
                )?,),
            )?,
        )?;
    }
    if name == "StoryboardSceneVideoSetSummaryV1" {
        cls.setattr(
            "binds",
            crate::classes::instance_method(
                m,
                name,
                "binds",
                wrap_pyfunction!(binds_scene_summary, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardSceneVideoReceiptV1" {
        cls.setattr(
            "from_verified_request",
            m.py().import("builtins")?.call_method1(
                "classmethod",
                (crate::classes::instance_method(
                    m,
                    name,
                    "from_verified_request",
                    wrap_pyfunction!(verified_scene, m)?.into_any(),
                )?,),
            )?,
        )?;
    }
    if name == "StoryboardSceneVideoReceiptV1" {
        cls.setattr(
            "binds_verified_request",
            crate::classes::instance_method(
                m,
                name,
                "binds_verified_request",
                wrap_pyfunction!(binds_scene_request, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardSceneVideoReceiptV1" {
        cls.setattr(
            "from_historical_evidence",
            m.py().import("builtins")?.call_method1(
                "classmethod",
                (crate::classes::instance_method(
                    m,
                    name,
                    "from_historical_evidence",
                    wrap_pyfunction!(historical_scene, m)?.into_any(),
                )?,),
            )?,
        )?;
    }
    if name == "StoryboardSceneVideoReceiptV1" {
        cls.setattr(
            "from_reconciled_claim",
            m.py().import("builtins")?.call_method1(
                "classmethod",
                (crate::classes::instance_method(
                    m,
                    name,
                    "from_reconciled_claim",
                    wrap_pyfunction!(reconciled_result, m)?.into_any(),
                )?,),
            )?,
        )?;
    }
    if name == "StoryboardImageProviderReceiptV1" {
        cls.setattr(
            "from_verified_request",
            m.py().import("builtins")?.call_method1(
                "classmethod",
                (crate::classes::instance_method(
                    m,
                    name,
                    "from_verified_request",
                    wrap_pyfunction!(verified_image, m)?.into_any(),
                )?,),
            )?,
        )?;
    }
    if name == "StoryboardImageProviderReceiptV1" {
        cls.setattr(
            "from_historical_evidence",
            m.py().import("builtins")?.call_method1(
                "classmethod",
                (crate::classes::instance_method(
                    m,
                    name,
                    "from_historical_evidence",
                    wrap_pyfunction!(historical_image, m)?.into_any(),
                )?,),
            )?,
        )?;
    }
    if name == "StoryboardImageProviderReceiptV1" {
        cls.setattr(
            "from_reconciled_claim",
            m.py().import("builtins")?.call_method1(
                "classmethod",
                (crate::classes::instance_method(
                    m,
                    name,
                    "from_reconciled_claim",
                    wrap_pyfunction!(reconciled_result, m)?.into_any(),
                )?,),
            )?,
        )?;
    }
    if name == "ReelsFactoryReceiptV3" {
        cls.setattr(
            "binds_scene_video_set",
            crate::classes::instance_method(
                m,
                name,
                "binds_scene_video_set",
                wrap_pyfunction!(factory_binds_scenes, m)?.into_any(),
            )?,
        )?;
    }
    if name == "ReelsFactoryReceiptV3" {
        cls.setattr(
            "binds_chain",
            crate::classes::instance_method(
                m,
                name,
                "binds_chain",
                wrap_pyfunction!(factory_binds_chain, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardSceneFanInManifestV1" {
        cls.setattr(
            "binds",
            crate::classes::instance_method(
                m,
                name,
                "binds",
                wrap_pyfunction!(fan_in_binds, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardSceneVideoSetReceiptV1" {
        cls.setattr(
            "_bind_scene_receipt_cardinality",
            crate::classes::instance_method(
                m,
                name,
                "_bind_scene_receipt_cardinality",
                wrap_pyfunction!(scene_count, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardSceneVideoSetReceiptV1" {
        cls.setattr(
            "_bind_scene_receipt_uniqueness",
            crate::classes::instance_method(
                m,
                name,
                "_bind_scene_receipt_uniqueness",
                wrap_pyfunction!(unique_scenes, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardSceneVideoSetReceiptV1" {
        cls.setattr(
            "_bind_projection_order",
            crate::classes::instance_method(
                m,
                name,
                "_bind_projection_order",
                wrap_pyfunction!(projection_order, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardSceneVideoSetReceiptV1" {
        cls.setattr(
            "_bind_projection_sequence",
            crate::classes::instance_method(
                m,
                name,
                "_bind_projection_sequence",
                wrap_pyfunction!(projection_sequence, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardSceneVideoSetReceiptV1" {
        cls.setattr(
            "binds",
            crate::classes::instance_method(
                m,
                name,
                "binds",
                wrap_pyfunction!(scene_set_binds, m)?.into_any(),
            )?,
        )?;
    }
    if name == "FactoryPaidBudgetResolutionV2" {
        cls.setattr(
            "from_verified",
            crate::classes::instance_method(
                m,
                name,
                "from_verified",
                wrap_pyfunction!(verify_resolution, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardExecutionManifestV1" {
        cls.setattr(
            "binds",
            crate::classes::instance_method(
                m,
                name,
                "binds",
                wrap_pyfunction!(manifest_binds, m)?.into_any(),
            )?,
        )?;
    }
    if name == "FactoryPaidOperationHistoricalEvidenceV2" {
        cls.setattr(
            "_bind_historical_resolution",
            crate::classes::instance_method(
                m,
                name,
                "_bind_historical_resolution",
                wrap_pyfunction!(history_bind_historical_resolution, m)?.into_any(),
            )?,
        )?;
    }
    if name == "FactoryPaidOperationHistoricalEvidenceV2" {
        cls.setattr(
            "_bind_historical_operation_scope",
            crate::classes::instance_method(
                m,
                name,
                "_bind_historical_operation_scope",
                wrap_pyfunction!(history_bind_historical_operation_scope, m)?.into_any(),
            )?,
        )?;
    }
    if name == "FactoryPaidOperationHistoricalEvidenceV2" {
        cls.setattr(
            "_bind_historical_image_scope",
            crate::classes::instance_method(
                m,
                name,
                "_bind_historical_image_scope",
                wrap_pyfunction!(history_bind_historical_image_scope, m)?.into_any(),
            )?,
        )?;
    }
    if name == "FactoryPaidOperationHistoricalEvidenceV2" {
        cls.setattr(
            "_bind_historical_video_scope",
            crate::classes::instance_method(
                m,
                name,
                "_bind_historical_video_scope",
                wrap_pyfunction!(history_bind_historical_video_scope, m)?.into_any(),
            )?,
        )?;
    }
    if name == "FactoryPaidOperationHistoricalEvidenceV2" {
        cls.setattr(
            "_bind_historical_timeline",
            crate::classes::instance_method(
                m,
                name,
                "_bind_historical_timeline",
                wrap_pyfunction!(history_bind_historical_timeline, m)?.into_any(),
            )?,
        )?;
    }
    if name == "FactoryPaidOperationHistoricalEvidenceV2" {
        cls.setattr(
            "_bind_historical_output",
            crate::classes::instance_method(
                m,
                name,
                "_bind_historical_output",
                wrap_pyfunction!(history_bind_historical_output, m)?.into_any(),
            )?,
        )?;
    }
    if name == "FactoryPaidOperationHistoricalEvidenceV2" {
        cls.setattr(
            "from_verified",
            m.py().import("builtins")?.call_method1(
                "classmethod",
                (crate::classes::instance_method(
                    m,
                    name,
                    "from_verified",
                    wrap_pyfunction!(historyfrom_verified, m)?.into_any(),
                )?,),
            )?,
        )?;
    }
    if name == "StoryboardSceneVideoRequestV1" {
        cls.setattr(
            "from_verified",
            m.py().import("builtins")?.call_method1(
                "classmethod",
                (crate::classes::instance_method(
                    m,
                    name,
                    "from_verified",
                    wrap_pyfunction!(mint_scene, m)?.into_any(),
                )?,),
            )?,
        )?;
    }
    if name == "StoryboardSceneVideoRequestV1" {
        cls.setattr(
            "_binds_manifest_authority_and_cost_profile",
            crate::classes::instance_method(
                m,
                name,
                "_binds_manifest_authority_and_cost_profile",
                wrap_pyfunction!(bind_scene_authority, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardImageProviderRequestV1" {
        cls.setattr(
            "from_verified",
            m.py().import("builtins")?.call_method1(
                "classmethod",
                (crate::classes::instance_method(
                    m,
                    name,
                    "from_verified",
                    wrap_pyfunction!(mint_image, m)?.into_any(),
                )?,),
            )?,
        )?;
    }
    if name == "StoryboardImageSetReceiptV1" {
        cls.setattr(
            "_bind_complete_image_order",
            crate::classes::instance_method(
                m,
                name,
                "_bind_complete_image_order",
                wrap_pyfunction!(image_order, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardImageSetReceiptV1" {
        cls.setattr(
            "_bind_unique_image_fields",
            crate::classes::instance_method(
                m,
                name,
                "_bind_unique_image_fields",
                wrap_pyfunction!(image_unique, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardImageSetReceiptV1" {
        cls.setattr(
            "_bind_complete_provider_receipts",
            crate::classes::instance_method(
                m,
                name,
                "_bind_complete_provider_receipts",
                wrap_pyfunction!(image_receipts, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardImageSetReceiptV1" {
        cls.setattr(
            "_bind_image_provider_projection",
            crate::classes::instance_method(
                m,
                name,
                "_bind_image_provider_projection",
                wrap_pyfunction!(image_projection, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardImageSetReceiptV1" {
        cls.setattr(
            "_current_authority_receipts",
            crate::classes::instance_method(
                m,
                name,
                "_current_authority_receipts",
                wrap_pyfunction!(current_image_receipts, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardImageSetReceiptV1" {
        cls.setattr(
            "_bind_current_authority_sources",
            crate::classes::instance_method(
                m,
                name,
                "_bind_current_authority_sources",
                wrap_pyfunction!(image_sources, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardImageSetReceiptV1" {
        cls.setattr(
            "_bind_image_set_lineage",
            crate::classes::instance_method(
                m,
                name,
                "_bind_image_set_lineage",
                wrap_pyfunction!(image_lineage, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardImageSetReceiptV1" {
        cls.setattr(
            "_bind_image_set_completion",
            crate::classes::instance_method(
                m,
                name,
                "_bind_image_set_completion",
                wrap_pyfunction!(image_completion, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardImageSetReceiptV1" {
        cls.setattr(
            "binds_paid_operations",
            crate::classes::instance_method(
                m,
                name,
                "binds_paid_operations",
                wrap_pyfunction!(paid_images, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardImageSetReceiptV1" {
        cls.setattr(
            "_binds_paid_image_authority",
            crate::classes::instance_method(
                m,
                name,
                "_binds_paid_image_authority",
                wrap_pyfunction!(paid_image_authority, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardImageSetReceiptV1" {
        cls.setattr(
            "_binds_paid_image_lineage",
            crate::classes::instance_method(
                m,
                name,
                "_binds_paid_image_lineage",
                wrap_pyfunction!(paid_image_lineage, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardImageSetReceiptV1" {
        cls.setattr(
            "_binds_paid_image_receipts",
            crate::classes::instance_method(
                m,
                name,
                "_binds_paid_image_receipts",
                wrap_pyfunction!(paid_image_receipts, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardImageSetReceiptV1" {
        cls.setattr(
            "_binds_all_initial_image_receipts",
            crate::classes::instance_method(
                m,
                name,
                "_binds_all_initial_image_receipts",
                wrap_pyfunction!(initial_images, m)?.into_any(),
            )?,
        )?;
    }
    if name == "StoryboardImageSetReceiptV1" {
        cls.setattr(
            "_binds_unchanged_regen_images",
            crate::classes::instance_method(
                m,
                name,
                "_binds_unchanged_regen_images",
                wrap_pyfunction!(unchanged_images, m)?.into_any(),
            )?,
        )?;
    }
    Ok(cls)
}
pub(super) fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(_assert_storage_key, m)?)?;
    m.add_function(wrap_pyfunction!(_assert_opaque_artifact_id, m)?)?;
    m.add_function(wrap_pyfunction!(_exclude_none, m)?)?;
    m.add_function(wrap_pyfunction!(_native_storyboard_model, m)?)?;
    Ok(())
}

fn scope<'p>(obj: &Obj<'p>, field_names: &[&str]) -> PyResult<Bound<'p, PyDict>> {
    let out = PyDict::new(obj.py());
    for k in field_names {
        out.set_item(k, obj.getattr(*k)?)?;
    }
    Ok(out)
}
#[pyfunction]
fn frame_plan<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(
        obj.getattr("shot")?
            .call_method1("get", ("beat_index",))?
            .eq(obj.getattr("beat_index")?)?,
        "shot must contain the matching beat_index",
    )?;
    let refs = obj.getattr("ordered_refs")?;
    check(
        obj.getattr("max_refs")?.ge(refs.len()?)?,
        "ordered_refs exceeds max_refs",
    )?;
    let keys = pyo3::types::PySet::empty(obj.py())?;
    let mut scoped = true;
    for x in refs.try_iter()? {
        let snapshot = x?.getattr("snapshot")?;
        keys.add(snapshot.getattr("storage_key")?)?;
        scoped &= snapshot
            .getattr("workspace_id")?
            .eq(obj.getattr("workspace_id")?)?;
    }
    check(
        refs.len()? == keys.len(),
        "ordered_refs contains duplicate storage keys",
    )?;
    check(scoped, "frame plan contains a cross-workspace reference")?;
    let opts = PyDict::new(obj.py());
    opts.set_item(
        "exclude",
        pyo3::types::PySet::new(obj.py(), ["plan_digest"])?,
    )?;
    check(
        obj.getattr("plan_digest")?
            .eq(obj.py().import(MOD)?.call_method(
                "canonical_contract_digest_v1",
                (obj,),
                Some(&opts),
            )?)?,
        "plan_digest does not match BeatFramePlanV1 payload",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn athena_receipt<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let plans = obj.getattr("frame_plans")?;
    let mut ordered = plans.len()? == 16;
    let mut scoped = true;
    for (i, plan) in plans.try_iter()?.enumerate() {
        let p = plan?;
        ordered &= p.getattr("beat_index")?.eq(i)?;
        for k in ["workspace_id", "run_id"] {
            scoped &= p.getattr(k)?.eq(obj.getattr(k)?)?;
        }
    }
    check(ordered, "Athena frame plans must cover beats exactly 0..15")?;
    check(scoped, "Athena frame plan scope does not match receipt")?;
    sealed(
        obj,
        "receipt_digest",
        "derive_athena_frame_plan_receipt_digest_v1",
        "receipt_digest does not match Athena frame-plan receipt",
    )
}
#[pyfunction]
fn authority<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let fields = scope(
        obj,
        &[
            "purpose",
            "plan_digest",
            "storyboard_draft_digest",
            "storyboard_approval_receipt_digest",
            "storyboard_scene_count",
            "image_source_beat_indices",
        ],
    )?;
    let m = obj.py().import(MOD)?;
    let expected = m.call_method("_expected_paid_phase_calls_v2", (), Some(&fields))?;
    check(
        obj.getattr("paid_calls")?
            .call_method0("model_dump")?
            .eq(expected)?,
        "paid_calls do not match exact authority purpose",
    )?;
    for (k, method, msg) in [
        (
            "approval_subject_digest",
            "derive_factory_paid_budget_approval_subject_digest_v2",
            "approval_subject_digest does not match paid scope",
        ),
        (
            "idempotency_key",
            "derive_factory_paid_budget_idempotency_key_v2",
            "idempotency_key does not match paid authority",
        ),
        (
            "authority_digest",
            "derive_factory_paid_budget_authority_digest_v2",
            "authority_digest does not match paid authority",
        ),
    ] {
        sealed(obj, k, method, msg)?;
    }
    Ok(obj.clone())
}
#[pyfunction]
fn pricing<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let policies = obj
        .py()
        .import(MOD)?
        .getattr("_FACTORY_COST_OPERATION_POLICY_V1")?
        .cast_into::<PyDict>()?;
    for (track, policy) in policies {
        let field = track.extract::<String>()?;
        let item = obj.getattr(&field)?;
        let units = item.getattr("max_units_per_operation")?;
        check(item.getattr("provider")?.eq(policy.get_item(0)?)?&&policy.get_item(1)?.contains(item.getattr("model")?)?&&item.getattr("billing_unit")?.eq(policy.get_item(2)?)?&&item.getattr("rate_microunits")?.le(policy.get_item(3)?)?&&(units.eq(policy.get_item(4)?)?||(field=="video"&&units.eq(15)?)),&format!("{field} operation pricing identity is not an allowed FactoryCostProfile.v1 operation"))?;
    }
    Ok(obj.clone())
}
fn progress_scope(obj: &Obj<'_>, stages: &str) -> PyResult<()> {
    let m = obj.py().import(MOD)?;
    let fields = scope(
        obj,
        &[
            "purpose",
            "storyboard_scene_count",
            "storyboard_execution_manifest_digest",
            "provider_attempts",
            "stage",
        ],
    )?;
    fields.set_item("allowed_stages", m.getattr(stages)?)?;
    m.call_method("_validate_v3_progress_scope", (), Some(&fields))?;
    Ok(())
}
#[pyfunction]
fn progress<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    progress_scope(obj, "_PROGRESS_STAGES_BY_PURPOSE_V3")?;
    sealed(
        obj,
        "receipt_digest",
        "derive_reels_factory_progress_receipt_digest_v3",
        "receipt_digest does not match V3 progress payload",
    )
}
#[pyfunction]
fn failure<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    progress_scope(obj, "_FAILURE_STAGES_BY_PURPOSE_V3")?;
    let opts = PyDict::new(obj.py());
    opts.set_item("mode", "python")?;
    let values = obj
        .getattr("provider_attempts")?
        .call_method("model_dump", (), Some(&opts))?
        .call_method0("values")?;
    let total = obj
        .py()
        .import("builtins")?
        .call_method1("sum", (values,))?;
    check(
        total.eq(0)? == obj.getattr("provider_call")?.eq("none")?,
        "provider_call must match observed provider attempts",
    )?;
    sealed(
        obj,
        "receipt_digest",
        "derive_reels_factory_failure_receipt_digest_v3",
        "receipt_digest does not match V3 failure payload",
    )
}
#[pyfunction]
fn structurally_binds(obj: &Obj<'_>, authority: &Obj<'_>) -> PyResult<bool> {
    let fields = scope(
        obj,
        &[
            "workspace_id",
            "run_id",
            "factory_revision",
            "idempotency_key",
            "all_beat_count",
            "purpose",
            "storyboard_scene_count",
            "paid_budget_authority_digest",
            "provider_attempts",
        ],
    )?;
    fields.set_item("authority", authority)?;
    obj.py()
        .import(MOD)?
        .call_method("_v3_factory_receipt_structurally_binds", (), Some(&fields))?
        .extract()
}

fn attr_eq(a: &Obj<'_>, key: &str, b: &Obj<'_>, other: &str) -> PyResult<bool> {
    a.getattr(key)?.eq(b.getattr(other)?)
}
fn same(a: &Obj<'_>, b: &Obj<'_>, fields: &[&str]) -> PyResult<bool> {
    for k in fields {
        if !attr_eq(a, k, b, k)? {
            return Ok(false);
        }
    }
    Ok(true)
}
fn utc<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    value.py().import(MOD)?.call_method1("_parse_utc", (value,))
}
#[pyfunction]
fn draft<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let rev = obj.getattr("revision")?;
    let parent = obj.getattr("parent_draft_digest")?;
    check(
        !rev.eq(1)? || parent.is_none(),
        "parent_draft_digest must be null for revision 1",
    )?;
    check(
        !rev.gt(1)? || !parent.is_none(),
        "parent_draft_digest is required after revision 1",
    )?;
    let kw = scope(obj, &["plan_digest"])?;
    obj.py().import(MOD)?.call_method(
        "_assert_card_permutations",
        (obj.getattr("cards")?,),
        Some(&kw),
    )?;
    sealed(
        obj,
        "draft_digest",
        "derive_storyboard_draft_digest_v1",
        "draft_digest does not match storyboard draft",
    )
}
#[pyfunction]
fn binds_image_set(obj: &Obj<'_>, image_set: &Obj<'_>) -> PyResult<bool> {
    Ok(same(
        obj,
        image_set,
        &["workspace_id", "run_id", "factory_revision", "plan_digest"],
    )? && attr_eq(obj, "image_set_receipt_digest", image_set, "receipt_digest")?)
}
#[pyfunction(signature=(obj,previous,*,replacement_image_set=None))]
fn successor(
    obj: &Obj<'_>,
    previous: &Obj<'_>,
    replacement_image_set: Option<&Obj<'_>>,
) -> PyResult<bool> {
    let images = if let Some(image_set) = replacement_image_set {
        obj.call_method1("binds_image_set", (image_set,))?
            .is_truthy()?
    } else {
        attr_eq(
            obj,
            "image_set_receipt_digest",
            previous,
            "image_set_receipt_digest",
        )?
    };
    Ok(same(
        obj,
        previous,
        &[
            "draft_id",
            "workspace_id",
            "run_id",
            "factory_revision",
            "plan_digest",
        ],
    )? && images
        && obj
            .getattr("revision")?
            .eq(previous.getattr("revision")?.add(1)?)?
        && attr_eq(obj, "parent_draft_digest", previous, "draft_digest")?)
}
#[pyfunction]
fn board_approval<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(
        attr_eq(obj, "transaction_audit_id", obj, "receipt_id")?,
        "transaction_audit_id must equal receipt_id",
    )?;
    sealed(
        obj,
        "receipt_digest",
        "derive_storyboard_approval_receipt_digest_v1",
        "receipt_digest does not match storyboard approval",
    )
}
#[pyfunction]
fn board_binds(obj: &Obj<'_>, draft: &Obj<'_>, image_set: &Obj<'_>) -> PyResult<bool> {
    Ok(draft
        .call_method1("binds_image_set", (image_set,))?
        .is_truthy()?
        && same(
            obj,
            draft,
            &[
                "workspace_id",
                "run_id",
                "factory_revision",
                "plan_digest",
                "draft_id",
            ],
        )?
        && attr_eq(obj, "draft_revision", draft, "revision")?
        && attr_eq(obj, "storyboard_draft_digest", draft, "draft_digest")?
        && attr_eq(obj, "image_set_receipt_digest", image_set, "receipt_digest")?)
}
#[pyfunction]
fn cost_profile<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(
        obj.getattr("all_beat_count")?.is_none() == obj.getattr("purpose_policies")?.is_none(),
        "all_beat_count and purpose policies must be present together",
    )?;
    check(
        utc(&obj.getattr("valid_until_utc")?)?.gt(utc(&obj.getattr("valid_from_utc")?)?)?,
        "valid_until_utc must follow valid_from_utc",
    )?;
    sealed(
        obj,
        "profile_digest",
        "derive_factory_cost_profile_digest_v1",
        "profile_digest does not match cost_profile",
    )
}
#[pyfunction]
fn valid_at(obj: &Obj<'_>, at_utc: &Obj<'_>) -> PyResult<bool> {
    let at = utc(at_utc)?;
    Ok(utc(&obj.getattr("valid_from_utc")?)?.le(&at)?
        && at.lt(utc(&obj.getattr("valid_until_utc")?)?)?)
}
#[pyfunction]
fn worst_case_cost_microunits<'p>(obj: &Obj<'p>, paid_calls: &Obj<'p>) -> PyResult<Obj<'p>> {
    let ops = obj.getattr("operations")?;
    let kw = PyDict::new(obj.py());
    kw.set_item("mode", "python")?;
    let mask = paid_calls.call_method("model_dump", (), Some(&kw))?;
    let mut total = pyo3::types::PyInt::new(obj.py(), 0).into_any();
    for k in ["script", "image", "video", "voice", "render"] {
        let op = ops.getattr(k)?;
        total = total.add(
            mask.get_item(k)?
                .mul(op.getattr("rate_microunits")?)?
                .mul(op.getattr("max_units_per_operation")?)?,
        )?;
    }
    Ok(total)
}
#[pyfunction]
fn budget_receipt<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(
        attr_eq(obj, "transaction_audit_id", obj, "receipt_id")?,
        "transaction_audit_id must equal receipt_id",
    )?;
    let fields = scope(
        obj,
        &[
            "purpose",
            "plan_digest",
            "storyboard_draft_digest",
            "storyboard_approval_receipt_digest",
            "storyboard_scene_count",
            "image_source_beat_indices",
        ],
    )?;
    let expected =
        obj.py()
            .import(MOD)?
            .call_method("_expected_paid_phase_calls_v2", (), Some(&fields))?;
    check(
        obj.getattr("paid_calls")?
            .call_method0("model_dump")?
            .eq(expected)?,
        "paid_calls do not match exact approval purpose",
    )?;
    sealed(
        obj,
        "approval_subject_digest",
        "derive_factory_paid_budget_approval_subject_digest_v2",
        "approval_subject_digest does not match paid scope",
    )?;
    let approved = utc(&obj.getattr("approved_at_utc")?)?;
    let expires = utc(&obj.getattr("expires_at_utc")?)?;
    check(
        expires.gt(&approved)?,
        "expires_at_utc must follow approved_at_utc",
    )?;
    let revoked = obj.getattr("revoked_at_utc")?;
    if !revoked.is_none() {
        let time = utc(&revoked)?;
        check(
            time.ge(approved)? && time.le(expires)?,
            "revoked_at_utc must fall within approval lifetime",
        )?;
    }
    sealed(
        obj,
        "receipt_digest",
        "derive_factory_paid_budget_approval_receipt_digest_v2",
        "receipt_digest does not match approval receipt",
    )
}
#[pyfunction(signature=(obj,authority,*,at_utc,resolver))]
fn authorizes<'p>(
    obj: &Obj<'p>,
    authority: &Obj<'p>,
    at_utc: &Obj<'p>,
    resolver: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    use pyo3::IntoPyObjectExt;
    if !obj
        .call_method1("structurally_binds", (authority,))?
        .is_truthy()?
    {
        return false.into_bound_py_any(obj.py());
    }
    let at = utc(at_utc)?;
    if at.lt(utc(&obj.getattr("approved_at_utc")?)?)?
        || at.ge(utc(&obj.getattr("expires_at_utc")?)?)?
        || !obj.getattr("revoked_at_utc")?.is_none()
    {
        return false.into_bound_py_any(obj.py());
    }
    let fields = scope(
        obj,
        &[
            "receipt_id",
            "receipt_digest",
            "workspace_id",
            "run_id",
            "factory_revision",
            "state_revision",
            "policy_version",
            "approval_subject_digest",
            "approver_account_id",
            "cost_profile_digest",
            "pricing_policy_revision",
            "purpose",
            "plan_digest",
            "storyboard_draft_digest",
            "storyboard_approval_receipt_digest",
            "storyboard_scene_count",
            "image_source_beat_indices",
        ],
    )?;
    resolver.call_method("is_current_approval", (), Some(&fields))
}

#[pyfunction]
fn budget_binds(obj: &Obj<'_>, authority: &Obj<'_>) -> PyResult<bool> {
    Ok(
        attr_eq(obj, "receipt_id", authority, "approval_receipt_id")?
            && attr_eq(obj, "receipt_digest", authority, "approval_receipt_digest")?
            && attr_eq(obj, "workspace_id", authority, "workspace_id")?
            && attr_eq(obj, "run_id", authority, "run_id")?
            && attr_eq(obj, "factory_revision", authority, "factory_revision")?
            && attr_eq(obj, "all_beat_count", authority, "all_beat_count")?
            && attr_eq(obj, "purpose", authority, "purpose")?
            && attr_eq(obj, "plan_digest", authority, "plan_digest")?
            && attr_eq(
                obj,
                "storyboard_draft_digest",
                authority,
                "storyboard_draft_digest",
            )?
            && attr_eq(
                obj,
                "storyboard_approval_receipt_digest",
                authority,
                "storyboard_approval_receipt_digest",
            )?
            && attr_eq(
                obj,
                "storyboard_scene_count",
                authority,
                "storyboard_scene_count",
            )?
            && attr_eq(
                obj,
                "image_source_beat_indices",
                authority,
                "image_source_beat_indices",
            )?
            && attr_eq(obj, "paid_calls", authority, "paid_calls")?
            && attr_eq(
                obj,
                "max_total_cost_microunits",
                authority,
                "max_total_cost_microunits",
            )?
            && attr_eq(obj, "currency", authority, "currency")?
            && attr_eq(obj, "cost_profile_digest", authority, "cost_profile_digest")?
            && attr_eq(
                obj,
                "pricing_policy_revision",
                authority,
                "pricing_policy_revision",
            )?
            && attr_eq(
                obj,
                "approval_subject_digest",
                authority,
                "approval_subject_digest",
            )?,
    )
}

fn proof_scope<'p>(
    manifest: &Obj<'p>,
    authority: &Obj<'p>,
    operation_proofs: &Obj<'p>,
) -> PyResult<Bound<'p, PyDict>> {
    let kw = PyDict::new(manifest.py());
    kw.set_item("manifest", manifest)?;
    kw.set_item("authority", authority)?;
    kw.set_item("operation_proofs", operation_proofs)?;
    Ok(kw)
}
#[pyfunction]
fn safe_projections<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let items = obj.getattr("beat_projections")?;
    let mut ordered = items.len()? == 16;
    let mut indices = Vec::new();
    for (i, v) in items.try_iter()?.enumerate() {
        let v = v?;
        ordered &= v.getattr("sequence_index")?.eq(i)?;
        indices.push(v.getattr("source_beat_index")?.extract::<usize>()?);
    }
    check(ordered, "safe beat projections must be ordered 0..15")?;
    indices.sort_unstable();
    check(
        indices.iter().copied().eq(0..16),
        "safe beat projections must cover source beats 0..15",
    )?;
    let mut current = -1;
    let mut repeat = 0;
    for v in items.try_iter()? {
        let v = v?;
        let saw = v.getattr("scene_sequence_index")?;
        if saw.eq(current + 1)? {
            current += 1;
            repeat = 0;
        } else {
            check(
                saw.eq(current)?,
                "safe scene projections must be contiguous and dense",
            )?;
        }
        check(
            v.getattr("repeat_index")?.eq(repeat)?,
            "safe repeat_index must be dense within each scene",
        )?;
        repeat += 1;
    }
    check(
        obj.getattr("storyboard_scene_count")?.eq(current + 1)?,
        "safe projections must reference every scene exactly",
    )?;
    sealed(
        obj,
        "summary_digest",
        "derive_storyboard_scene_video_set_summary_digest_v1",
        "summary_digest does not match scene video set summary",
    )
}
#[pyfunction(signature=(cls,receipt,*,manifest,authority,operation_proofs))]
fn scene_summary<'p>(
    cls: &Obj<'p>,
    receipt: &Obj<'p>,
    manifest: &Obj<'p>,
    authority: &Obj<'p>,
    operation_proofs: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    check(
        receipt
            .call_method1("binds", (manifest, authority, operation_proofs))?
            .is_truthy()?,
        "scene video summary requires verified live or historical proof",
    )?;
    let py = cls.py();
    let m = py.import(MOD)?;
    let list = PyList::empty(py);
    for item in receipt.getattr("beat_projections")?.try_iter()? {
        let d = scope(
            &item?,
            &[
                "sequence_index",
                "source_beat_index",
                "scene_sequence_index",
                "scene_digest",
                "repeat_index",
            ],
        )?;
        d.set_item(
            "contract_version",
            "StoryboardBeatSceneProjectionSummary.v1",
        )?;
        d.set_item(
            "projection_digest",
            m.call_method1(
                "derive_storyboard_beat_scene_projection_summary_digest_v1",
                (&d,),
            )?,
        )?;
        list.append(d)?;
    }
    let data = scope(
        receipt,
        &[
            "workspace_id",
            "run_id",
            "factory_revision",
            "plan_digest",
            "storyboard_execution_manifest_digest",
            "final_production_authority_digest",
            "storyboard_scene_count",
            "completed_at_utc",
        ],
    )?;
    data.set_item("contract_version", "StoryboardSceneVideoSetSummary.v1")?;
    data.set_item("beat_projections", list)?;
    data.set_item(
        "scene_video_set_receipt_digest",
        receipt.getattr("receipt_digest")?,
    )?;
    data.set_item(
        "summary_digest",
        m.call_method1(
            "derive_storyboard_scene_video_set_summary_digest_v1",
            (&data,),
        )?,
    )?;
    cls.call_method1("model_validate", (data,))
}
#[pyfunction(signature=(obj,receipt,*,manifest,authority,operation_proofs))]
fn binds_scene_summary(
    obj: &Obj<'_>,
    receipt: &Obj<'_>,
    manifest: &Obj<'_>,
    authority: &Obj<'_>,
    operation_proofs: &Obj<'_>,
) -> PyResult<bool> {
    obj.eq(obj.call_method(
        "from_receipt",
        (receipt,),
        Some(&proof_scope(manifest, authority, operation_proofs)?),
    )?)
}
#[pyfunction]
fn durable_url<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    value
        .py()
        .import(MOD)?
        .call_method1("_assert_https_url", (value,))?;
    Ok(value.clone())
}
#[pyfunction]
fn completion_digest<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    sealed(
        obj,
        "summary_digest",
        "derive_reels_factory_completion_summary_digest_v3",
        "summary_digest does not match factory completion",
    )
}
#[pyfunction(signature=(cls,receipt,*,scene_video_set_summary,manifest,authority,operation_proofs))]
fn factory_summary<'p>(
    cls: &Obj<'p>,
    receipt: &Obj<'p>,
    scene_video_set_summary: &Obj<'p>,
    manifest: &Obj<'p>,
    authority: &Obj<'p>,
    operation_proofs: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let kw = proof_scope(manifest, authority, operation_proofs)?;
    let chain_kw = kw.copy()?;
    chain_kw.del_item("operation_proofs")?;
    chain_kw.set_item("verified_requests", operation_proofs)?;
    let fan = receipt.getattr("fan_in_manifest")?;
    let set = fan.getattr("storyboard_scene_video_set_receipt")?;
    check(
        receipt
            .call_method("binds_chain", (&fan, &set), Some(&chain_kw))?
            .is_truthy()?
            && scene_video_set_summary
                .call_method("binds", (&set,), Some(&kw))?
                .is_truthy()?,
        "factory summary requires verified terminal proof chain",
    )?;
    let data = scope(
        receipt,
        &[
            "workspace_id",
            "run_id",
            "factory_revision",
            "plan_digest",
            "paid_budget_authority_digest",
            "storyboard_execution_manifest_digest",
            "storyboard_scene_video_set_receipt_digest",
            "fan_in_manifest_digest",
            "status",
            "output_url",
            "output_sha256",
        ],
    )?;
    data.set_item("contract_version", "ReelsFactoryCompletionSummary.v3")?;
    data.set_item(
        "storyboard_scene_video_set_summary_digest",
        scene_video_set_summary.getattr("summary_digest")?,
    )?;
    let rendered = receipt.getattr("final_render_receipt")?;
    data.set_item(
        "final_render_receipt_digest",
        rendered.getattr("receipt_digest")?,
    )?;
    data.set_item("rendered_at_utc", rendered.getattr("rendered_at_utc")?)?;
    data.set_item("factory_receipt_digest", receipt.getattr("receipt_digest")?)?;
    data.set_item(
        "summary_digest",
        cls.py().import(MOD)?.call_method1(
            "derive_reels_factory_completion_summary_digest_v3",
            (&data,),
        )?,
    )?;
    cls.call_method1("model_validate", (data,))
}
#[pyfunction(signature=(obj,receipt,*,scene_video_set_summary,manifest,authority,operation_proofs))]
fn binds_factory_summary(
    obj: &Obj<'_>,
    receipt: &Obj<'_>,
    scene_video_set_summary: &Obj<'_>,
    manifest: &Obj<'_>,
    authority: &Obj<'_>,
    operation_proofs: &Obj<'_>,
) -> PyResult<bool> {
    let kw = proof_scope(manifest, authority, operation_proofs)?;
    kw.set_item("scene_video_set_summary", scene_video_set_summary)?;
    obj.eq(obj.call_method("from_receipt", (receipt,), Some(&kw))?)
}

#[pyfunction]
fn image_result<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let request = obj.getattr("request")?;
    check(
        same(obj, &request, &["operation_key", "provider", "model"])?
            && attr_eq(obj, "artifact_id", &request, "expected_artifact_id")?
            && attr_eq(obj, "storage_key", &request, "expected_storage_key")?,
        "provider result does not match exact verified request",
    )?;
    check(
        !utc(&obj.getattr("completed_at_utc")?)?.lt(utc(&obj.getattr("started_at_utc")?)?)?,
        "completed_at_utc must not precede started_at_utc",
    )?;
    sealed(
        obj,
        "receipt_digest",
        "derive_storyboard_image_provider_receipt_digest_v1",
        "receipt_digest does not match image provider receipt",
    )
}
#[pyfunction]
fn scene_result<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(
        same(
            &obj.getattr("artifact")?,
            &obj.getattr("request")?,
            &["duration_ms", "width", "height"],
        )?,
        "video artifact output profile does not match request",
    )?;
    sealed(
        obj,
        "receipt_digest",
        "derive_storyboard_scene_video_receipt_digest_v1",
        "receipt_digest does not match scene video receipt",
    )
}
#[pyfunction(signature=(cls,value,*,request))]
fn verified_image<'p>(cls: &Obj<'p>, value: &Obj<'p>, request: &Obj<'p>) -> PyResult<Obj<'p>> {
    let expected = cls.py().import(MOD)?.call_method1(
        "require_verified_storyboard_image_provider_request_v1",
        (request,),
    )?;
    let receipt = cls.call_method1("model_validate", (value,))?;
    check(
        receipt.getattr("request")?.eq(expected)?,
        "provider receipt does not bind verified image request",
    )?;
    Ok(receipt)
}
#[pyfunction]
fn binds_scene_request(obj: &Obj<'_>, request: &Obj<'_>) -> PyResult<bool> {
    match obj.py().import(MOD)?.call_method1(
        "require_verified_storyboard_scene_video_request_v1",
        (request,),
    ) {
        Ok(expected) => obj.getattr("request")?.eq(expected),
        Err(error) if error.is_instance_of::<pyo3::exceptions::PyTypeError>(obj.py()) => Ok(false),
        Err(error) => Err(error),
    }
}
#[pyfunction(signature=(cls,value,*,request))]
fn verified_scene<'p>(cls: &Obj<'p>, value: &Obj<'p>, request: &Obj<'p>) -> PyResult<Obj<'p>> {
    let data = cls
        .py()
        .import(MOD)?
        .call_method1("_as_json_dict", (value,))?;
    let receipt = cls.call_method1("model_validate", (data,))?;
    check(
        receipt
            .call_method1("binds_verified_request", (request,))?
            .is_truthy()?,
        "receipt does not bind the exact verified request",
    )?;
    Ok(receipt)
}
fn historical_result<'p>(
    cls: &Obj<'p>,
    value: &Obj<'p>,
    request: &Obj<'p>,
    evidence: &Obj<'p>,
    scene: bool,
) -> PyResult<Obj<'p>> {
    let m = cls.py().import(MOD)?;
    let data = if scene {
        m.call_method1("_as_json_dict", (value,))?
    } else {
        value.clone()
    };
    let receipt = cls.call_method1("model_validate", (data,))?;
    let historical = m.call_method1(
        "require_verified_factory_paid_operation_historical_evidence_v2",
        (evidence,),
    )?;
    let (method, message) = if scene {
        (
            "_historical_evidence_binds_scene_receipt_v2",
            "historical evidence does not bind scene video receipt",
        )
    } else {
        (
            "_historical_evidence_binds_image_receipt_v2",
            "historical evidence does not bind image receipt",
        )
    };
    check(
        receipt.getattr("request")?.eq(request)?
            && m.call_method1(method, (historical, &receipt))?
                .is_truthy()?,
        message,
    )?;
    Ok(receipt)
}
#[pyfunction(signature=(cls,value,*,request,evidence))]
fn historical_image<'p>(
    cls: &Obj<'p>,
    value: &Obj<'p>,
    request: &Obj<'p>,
    evidence: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    historical_result(cls, value, request, evidence, false)
}
#[pyfunction(signature=(cls,value,*,request,evidence))]
fn historical_scene<'p>(
    cls: &Obj<'p>,
    value: &Obj<'p>,
    request: &Obj<'p>,
    evidence: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    historical_result(cls, value, request, evidence, true)
}
#[pyfunction(signature=(cls,value,*,request,reconciliation))]
fn reconciled_result<'p>(
    cls: &Obj<'p>,
    value: &Obj<'p>,
    request: &Obj<'p>,
    reconciliation: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let params = PyDict::new(cls.py());
    params.set_item("request", request)?;
    params.set_item("evidence", reconciliation)?;
    cls.call_method("from_historical_evidence", (value,), Some(&params))
}

#[pyfunction]
fn terminal_factory<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let render = obj.getattr("final_render_receipt")?;
    let fan_in = obj.getattr("fan_in_manifest")?;
    if (!fan_in
        .getattr("workspace_id")?
        .eq(&obj.getattr("workspace_id")?)?
        || !fan_in.getattr("run_id")?.eq(&obj.getattr("run_id")?)?
        || !fan_in
            .getattr("factory_revision")?
            .eq(&obj.getattr("factory_revision")?)?
        || !fan_in
            .getattr("plan_digest")?
            .eq(&obj.getattr("plan_digest")?)?
        || !fan_in
            .getattr("paid_budget_authority_digest")?
            .eq(&obj.getattr("paid_budget_authority_digest")?)?
        || !fan_in
            .getattr("storyboard_execution_manifest_digest")?
            .eq(&obj.getattr("storyboard_execution_manifest_digest")?)?
        || !fan_in
            .getattr("storyboard_scene_video_set_receipt_digest")?
            .eq(&obj.getattr("storyboard_scene_video_set_receipt_digest")?)?
        || !fan_in
            .getattr("manifest_digest")?
            .eq(&obj.getattr("fan_in_manifest_digest")?)?)
    {
        return Err(PyValueError::new_err(
            "storyboard scene fan-in does not match factory",
        ));
    }
    if (!render
        .getattr("workspace_id")?
        .eq(&obj.getattr("workspace_id")?)?
        || !render.getattr("run_id")?.eq(&obj.getattr("run_id")?)?
        || !render
            .getattr("factory_revision")?
            .eq(&obj.getattr("factory_revision")?)?)
    {
        return Err(PyValueError::new_err(
            "final render receipt scope does not match factory",
        ));
    }
    if !render
        .getattr("fan_in_manifest_digest")?
        .eq(&obj.getattr("fan_in_manifest_digest")?)?
    {
        return Err(PyValueError::new_err(
            "fan_in_manifest_digest does not match final render receipt",
        ));
    }
    if !render
        .getattr("output_url")?
        .eq(&obj.getattr("output_url")?)?
    {
        return Err(PyValueError::new_err(
            "output_url does not match final render receipt",
        ));
    }
    if !render
        .getattr("output_artifact")?
        .getattr("sha256")?
        .eq(&obj.getattr("output_sha256")?)?
    {
        return Err(PyValueError::new_err(
            "output_sha256 does not match final render artifact",
        ));
    }
    let durations = PyList::empty(obj.py());
    for caption in fan_in.getattr("captions")?.try_iter()? {
        durations.append(caption?.getattr("duration_ms")?)?;
    }
    let expected_duration_ms = obj
        .py()
        .import("builtins")?
        .call_method1("sum", (durations,))?;
    if !render
        .getattr("output_artifact")?
        .getattr("duration_ms")?
        .eq(&expected_duration_ms)?
    {
        return Err(PyValueError::new_err(
            "final render duration does not match edited timeline",
        ));
    }
    if !obj.getattr("receipt_digest")?.eq(&obj
        .py()
        .import(MOD)?
        .call_method1("derive_reels_factory_receipt_digest_v3", (&obj,))?)?
    {
        return Err(PyValueError::new_err(
            "receipt_digest does not match reels factory receipt",
        ));
    }
    Ok(obj.clone())
}
#[pyfunction]
fn factory_binds_scenes<'p>(obj: &Obj<'p>, receipt: &Obj<'p>) -> PyResult<bool> {
    Ok((obj
        .getattr("workspace_id")?
        .eq(&receipt.getattr("workspace_id")?)?
        && obj.getattr("run_id")?.eq(&receipt.getattr("run_id")?)?
        && obj
            .getattr("factory_revision")?
            .eq(&receipt.getattr("factory_revision")?)?
        && obj
            .getattr("plan_digest")?
            .eq(&receipt.getattr("plan_digest")?)?
        && obj
            .getattr("paid_budget_authority_digest")?
            .eq(&receipt.getattr("final_production_authority_digest")?)?
        && obj
            .getattr("storyboard_execution_manifest_digest")?
            .eq(&receipt.getattr("storyboard_execution_manifest_digest")?)?
        && obj
            .getattr("storyboard_scene_video_set_receipt_digest")?
            .eq(&receipt.getattr("receipt_digest")?)?
        && obj
            .getattr("fan_in_manifest")?
            .getattr("storyboard_scene_video_set_receipt")?
            .eq(&receipt)?))
}
#[pyfunction(signature=(obj,fan_in,scene_video_set,*,manifest,authority,verified_requests))]
fn factory_binds_chain<'p>(
    obj: &Obj<'p>,
    fan_in: &Obj<'p>,
    scene_video_set: &Obj<'p>,
    manifest: &Obj<'p>,
    authority: &Obj<'p>,
    verified_requests: &Obj<'p>,
) -> PyResult<bool> {
    Ok((obj.getattr("fan_in_manifest")?.eq(&fan_in)?
        && obj
            .getattr("fan_in_manifest_digest")?
            .eq(&fan_in.getattr("manifest_digest")?)?
        && fan_in
            .getattr("storyboard_scene_video_set_receipt")?
            .eq(&scene_video_set)?
        && fan_in
            .getattr("storyboard_scene_video_set_receipt_digest")?
            .eq(&scene_video_set.getattr("receipt_digest")?)?
        && obj
            .call_method1("binds_scene_video_set", (&scene_video_set,))?
            .is_truthy()?
        && obj
            .getattr("final_render_receipt")?
            .getattr("fan_in_manifest_digest")?
            .eq(&fan_in.getattr("manifest_digest")?)?
        && fan_in
            .call_method1("binds", (&manifest, &authority, &verified_requests))?
            .is_truthy()?))
}

fn field_values<'p>(items: &Obj<'p>, name: &str) -> PyResult<Bound<'p, PyList>> {
    let values = PyList::empty(items.py());
    for item in items.try_iter()? {
        values.append(item?.getattr(name)?)?;
    }
    Ok(values)
}
#[pyfunction]
fn fan_in<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let builtins = py.import("builtins")?;
    let m = py.import(MOD)?;
    let scene_set = obj.getattr("storyboard_scene_video_set_receipt")?;
    check(
        same(
            &scene_set,
            obj,
            &[
                "workspace_id",
                "run_id",
                "factory_revision",
                "plan_digest",
                "storyboard_execution_manifest_digest",
            ],
        )? && attr_eq(
            &scene_set,
            "final_production_authority_digest",
            obj,
            "paid_budget_authority_digest",
        )? && attr_eq(
            &scene_set,
            "receipt_digest",
            obj,
            "storyboard_scene_video_set_receipt_digest",
        )?,
        "scene video set scope or digest does not match fan-in",
    )?;
    let artifacts = obj.getattr("audio_artifacts")?;
    for item in artifacts.try_iter()? {
        m.call_method1("_assert_audio_artifact", (item?,))?;
    }
    let order = field_values(&artifacts, "beat_index")?;
    let expected = PyList::new(py, 0..16)?;
    check(
        order.eq(field_values(
            &scene_set.getattr("beat_projections")?,
            "source_beat_index",
        )?)? && builtins.call_method1("sorted", (&order,))?.eq(&expected)?,
        "audio artifacts must match beat projection source order",
    )?;
    for field in ["artifact_id", "uri", "execution_id"] {
        let values = field_values(&artifacts, field)?;
        check(
            builtins.call_method1("set", (&values,))?.len()? == values.len(),
            &format!("audio artifact {field} values must be unique"),
        )?;
    }
    let captions = obj.getattr("captions")?;
    check(
        field_values(&captions, "sequence_index")?.eq(&expected)?,
        "captions must be in sequence order 0..15",
    )?;
    check(
        builtins
            .call_method1("sorted", (field_values(&captions, "source_beat_index")?,))?
            .eq(&expected)?,
        "captions must cover source beats exactly 0..15",
    )?;
    check(
        obj.getattr("caption_set_digest")?
            .eq(m.call_method1("derive_storyboard_caption_set_digest_v1", (&captions,))?)?,
        "caption_set_digest must bind ordered captions",
    )?;
    let duration = builtins.call_method1("sum", (field_values(&captions, "duration_ms")?,))?;
    check(
        duration.ge(45000)? && duration.le(55000)?,
        "fan-in duration must be between 45 and 55 seconds",
    )?;
    let audio = PyList::empty(py);
    for item in artifacts.try_iter()? {
        audio.append(crate::storyboard_budget::dumped(&item?)?)?;
    }
    let body = PyDict::new(py);
    body.set_item("audio_artifacts", audio)?;
    check(
        obj.getattr("audio_mix_digest")?
            .eq(m.call_method1("canonical_contract_digest_v1", (body,))?)?,
        "audio_mix_digest must bind ordered audio artifacts",
    )?;
    sealed(
        obj,
        "manifest_digest",
        "derive_storyboard_scene_fan_in_manifest_digest_v1",
        "manifest_digest does not match storyboard scene fan-in",
    )
}
#[pyfunction]
fn fan_in_binds(
    obj: &Obj<'_>,
    manifest: &Obj<'_>,
    authority: &Obj<'_>,
    verified_requests: &Obj<'_>,
) -> PyResult<bool> {
    let py = obj.py();
    let m = py.import(MOD)?;
    let resolved = m.call_method1(
        "_resolve_terminal_paid_budget_resolution_v2",
        (authority, verified_requests),
    )?;
    if resolved.is_none() {
        return Ok(false);
    }
    let paid = resolved.getattr("paid_budget_authority")?;
    let expected = PyList::empty(py);
    for card in manifest.getattr("cards")?.try_iter()? {
        let card = card?;
        let body = scope(
            &card,
            &["source_beat_index", "sequence_index", "duration_ms"],
        )?;
        body.set_item(
            "contract_version",
            m.getattr("STORYBOARD_BEAT_CAPTION_VERSION_V1")?,
        )?;
        body.set_item("text_content", card.getattr("caption_text")?)?;
        body.set_item(
            "caption_digest",
            m.call_method1("derive_storyboard_beat_caption_digest_v1", (&body,))?,
        )?;
        expected.append(
            m.getattr("StoryboardBeatCaptionV1")?
                .call_method1("model_validate", (body,))?,
        )?;
    }
    Ok(same(
        obj,
        manifest,
        &["workspace_id", "run_id", "factory_revision", "plan_digest"],
    )? && attr_eq(
        obj,
        "paid_budget_authority_digest",
        &paid,
        "authority_digest",
    )? && attr_eq(
        obj,
        "storyboard_execution_manifest_digest",
        manifest,
        "manifest_digest",
    )? && same(
        &paid,
        manifest,
        &[
            "storyboard_draft_digest",
            "storyboard_approval_receipt_digest",
        ],
    )? && obj.getattr("captions")?.eq(expected.to_tuple())?
        && obj
            .getattr("storyboard_scene_video_set_receipt")?
            .call_method1("binds", (manifest, authority, verified_requests))?
            .is_truthy()?)
}

#[pyfunction]
fn scene_set<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let receipts = obj.getattr("scene_video_receipts")?;
    for name in [
        "_bind_scene_receipt_cardinality",
        "_bind_scene_receipt_uniqueness",
    ] {
        obj.call_method1(name, (&receipts,))?;
    }
    obj.call_method0("_bind_projection_order")?;
    obj.call_method1("_bind_projection_sequence", (receipts,))?;
    sealed(
        obj,
        "receipt_digest",
        "derive_storyboard_scene_video_set_receipt_digest_v1",
        "receipt_digest does not match scene video set",
    )
}
#[pyfunction]
fn scene_count(obj: &Obj<'_>, scene_receipts: &Obj<'_>) -> PyResult<()> {
    let count = scene_receipts.len()?;
    check(
        obj.getattr("storyboard_scene_count")?.eq(count)?,
        "scene video receipt count must equal storyboard_scene_count",
    )?;
    let requests = field_values(scene_receipts, "request")?;
    check(
        field_values(&requests, "scene_sequence_index")?.eq(PyList::new(obj.py(), 0..count)?)?,
        "scene video receipts must use dense sequence order",
    )
}
fn unique_fields(items: &Obj<'_>, fields: &[&str], prefix: &str) -> PyResult<()> {
    for field in fields {
        let values = field_values(items, field)?;
        check(
            items
                .py()
                .import("builtins")?
                .call_method1("set", (&values,))?
                .len()?
                == values.len(),
            &format!("{prefix} {field} values must be unique"),
        )?;
    }
    Ok(())
}
#[pyfunction]
fn unique_scenes(_obj: &Obj<'_>, scene_receipts: &Obj<'_>) -> PyResult<()> {
    unique_fields(
        &field_values(scene_receipts, "request")?,
        &[
            "scene_id",
            "scene_digest",
            "generation_nonce",
            "request_digest",
            "execution_request_digest",
            "idempotency_key",
        ],
        "scene video request",
    )?;
    unique_fields(
        scene_receipts,
        &["provider_job_id", "receipt_digest"],
        "scene video",
    )?;
    unique_fields(
        &field_values(scene_receipts, "artifact")?,
        &["artifact_id", "storage_key"],
        "scene video artifact",
    )
}
#[pyfunction]
fn projection_order(obj: &Obj<'_>) -> PyResult<()> {
    let items = obj.getattr("beat_projections")?;
    let expected = PyList::new(obj.py(), 0..16)?;
    check(
        field_values(&items, "sequence_index")?.eq(&expected)?,
        "beat projections must be in sequence order 0..15",
    )?;
    check(
        obj.py()
            .import("builtins")?
            .call_method1("sorted", (field_values(&items, "source_beat_index")?,))?
            .eq(&expected)?,
        "beat projections must cover source beats exactly 0..15",
    )
}
fn projection_artifact(proj: &Obj<'_>, artifact: &Obj<'_>) -> PyResult<bool> {
    Ok(attr_eq(proj, "video_artifact_id", artifact, "artifact_id")?
        && attr_eq(proj, "video_artifact_digest", artifact, "artifact_digest")?)
}
#[pyfunction]
fn projection_sequence(obj: &Obj<'_>, scene_receipts: &Obj<'_>) -> PyResult<()> {
    let mut scene = -1;
    let mut repeat = 0;
    for item in obj.getattr("beat_projections")?.try_iter()? {
        let item = item?;
        let index = item.getattr("scene_sequence_index")?;
        if index.eq(scene + 1)? {
            scene += 1;
            repeat = 0;
        } else {
            check(
                index.eq(scene)?,
                "beat projection scenes must be contiguous and dense",
            )?;
        }
        check(
            item.getattr("repeat_index")?.eq(repeat)?,
            "repeat_index must be dense within its scene run",
        )?;
        let receipt = scene_receipts.get_item(scene)?;
        check(
            same(&item, &receipt.getattr("request")?, &["scene_digest"])?
                && projection_artifact(&item, &receipt.getattr("artifact")?)?,
            "beat projection does not match its scene video",
        )?;
        repeat += 1;
    }
    check(
        obj.getattr("storyboard_scene_count")?.eq(scene + 1)?,
        "every scene video must be referenced by a beat projection",
    )
}
#[pyfunction]
fn scene_set_binds(
    obj: &Obj<'_>,
    manifest: &Obj<'_>,
    authority: &Obj<'_>,
    verified_requests: &Obj<'_>,
) -> PyResult<bool> {
    let py = obj.py();
    let m = py.import(MOD)?;
    let resolved = m.call_method1(
        "_resolve_terminal_paid_budget_resolution_v2",
        (authority, verified_requests),
    )?;
    if resolved.is_none() {
        return Ok(false);
    }
    let paid = resolved.getattr("paid_budget_authority")?;
    let profile = resolved.getattr("cost_profile")?;
    let count = obj.getattr("storyboard_scene_count")?;
    let scenes = manifest.getattr("scenes")?;
    let scope_fields = ["workspace_id", "run_id", "factory_revision", "plan_digest"];
    if !(paid.getattr("purpose")?.eq("final_production")?
        && same(&paid, manifest, &scope_fields)?
        && attr_eq(
            &paid,
            "authority_digest",
            obj,
            "final_production_authority_digest",
        )?
        && paid.getattr("storyboard_scene_count")?.eq(&count)?
        && same(
            &paid,
            manifest,
            &[
                "storyboard_draft_digest",
                "storyboard_approval_receipt_digest",
            ],
        )?
        && attr_eq(
            manifest,
            "final_production_authority_digest",
            &paid,
            "authority_digest",
        )?
        && attr_eq(
            manifest,
            "manifest_digest",
            obj,
            "storyboard_execution_manifest_digest",
        )?
        && same(manifest, obj, &scope_fields)?
        && count.eq(scenes.len()?)?
        && count.eq(verified_requests.len()?)?)
    {
        return Ok(false);
    }
    let by_source = PyDict::new(py);
    for (i, scene) in scenes.try_iter()?.enumerate() {
        let scene = scene?;
        for source in scene.getattr("source_beat_indices")?.try_iter()? {
            by_source.set_item(source?, (i, &scene))?;
        }
    }
    let builtins = py.import("builtins")?;
    let strict = PyDict::new(py);
    strict.set_item("strict", true)?;
    let receipts = obj.getattr("scene_video_receipts")?;
    for (i, group) in builtins
        .call_method(
            "zip",
            (&scenes, &receipts, verified_requests),
            Some(&strict),
        )?
        .try_iter()?
        .enumerate()
    {
        let group = group?;
        let scene = group.get_item(0)?;
        let receipt = group.get_item(1)?;
        let cap = group.get_item(2)?;
        let req = receipt.getattr("request")?;
        if !(m
            .call_method1("_scene_receipt_binds_operation_proof_v2", (&receipt, cap))?
            .is_truthy()?
            && req.getattr("scene_sequence_index")?.eq(i)?
            && same(&req, &scene, &["scene_id", "scene_digest"])?
            && attr_eq(
                &req.getattr("anchor")?,
                "selected_artifact",
                &scene,
                "anchor_selected_artifact",
            )?
            && attr_eq(
                &req,
                "storyboard_execution_manifest_digest",
                manifest,
                "manifest_digest",
            )?
            && attr_eq(
                &req,
                "final_production_authority_digest",
                &paid,
                "authority_digest",
            )?
            && attr_eq(&req, "cost_profile_digest", &profile, "profile_digest")?
            && same(&req, &profile, &["pricing_policy_revision"])?
            && same(
                &req,
                &profile.getattr("operations")?.getattr("video")?,
                &["provider", "model"],
            )?)
        {
            return Ok(false);
        }
    }
    for group in builtins
        .call_method(
            "zip",
            (manifest.getattr("cards")?, obj.getattr("beat_projections")?),
            Some(&strict),
        )?
        .try_iter()?
    {
        let group = group?;
        let card = group.get_item(0)?;
        let proj = group.get_item(1)?;
        let source = card.getattr("source_beat_index")?;
        let entry = by_source.as_any().get_item(&source)?;
        let index = entry.get_item(0)?;
        let scene = entry.get_item(1)?;
        let receipt = receipts.get_item(&index)?;
        if !(same(&proj, &card, &["sequence_index", "source_beat_index"])?
            && proj.getattr("scene_sequence_index")?.eq(index)?
            && same(&proj, &scene, &["scene_digest"])?
            && projection_artifact(&proj, &receipt.getattr("artifact")?)?
            && proj.getattr("repeat_index")?.eq(scene
                .getattr("source_beat_indices")?
                .call_method1("index", (source,))?)?)
        {
            return Ok(false);
        }
    }
    Ok(true)
}

#[pyfunction]
fn resolution<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let authority = obj.getattr("paid_budget_authority")?;
    let approval = obj.getattr("approval_receipt")?;
    let profile = obj.getattr("cost_profile")?;
    check(
        approval
            .call_method1("structurally_binds", (&authority,))?
            .is_truthy()?,
        "approval_receipt does not bind paid_budget_authority",
    )?;
    check(
        profile.getattr("all_beat_count")?.eq(16)?
            && !profile.getattr("purpose_policies")?.is_none(),
        "cost_profile requires current two-stage purpose policies",
    )?;
    check(
        profile.getattr("currency")?.eq("USD")?
            && authority.getattr("currency")?.eq("USD")?
            && approval.getattr("currency")?.eq("USD")?,
        "V2 paid execution currency requires USD cost truth",
    )?;
    check(
        attr_eq(
            &profile,
            "profile_digest",
            &authority,
            "cost_profile_digest",
        )? && same(&profile, &authority, &["pricing_policy_revision"])?,
        "cost_profile does not match paid authority",
    )?;
    check(
        authority
            .getattr("max_total_cost_microunits")?
            .eq(profile.call_method1(
                "worst_case_cost_microunits",
                (authority.getattr("paid_calls")?,),
            )?)?,
        "paid authority cost cap does not match cost_profile",
    )?;
    Ok(obj.clone())
}
#[pyfunction(signature=(obj,*,at_utc,resolver))]
fn verify_resolution<'p>(obj: &Obj<'p>, at_utc: &Obj<'p>, resolver: &Obj<'p>) -> PyResult<Obj<'p>> {
    let canonical = obj
        .py()
        .import(MOD)?
        .getattr("FactoryPaidBudgetResolutionV2")?
        .call_method1(
            "model_validate_json",
            (obj.call_method0("model_dump_json")?,),
        )?;
    check(
        valid_at(&canonical.getattr("cost_profile")?, at_utc)?,
        "paid execution requires a current cost profile",
    )?;
    check(
        authorizes(
            &canonical.getattr("approval_receipt")?,
            &canonical.getattr("paid_budget_authority")?,
            at_utc,
            resolver,
        )?
        .is_truthy()?,
        "authority requires current durable approval",
    )?;
    crate::storyboard_capabilities::mint(crate::storyboard_capabilities::AUTH, &canonical)
}

#[pyfunction]
fn execution_manifest<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let m = obj.py().import(MOD)?;
    let cards = obj.getattr("cards")?;
    let images = obj.getattr("images")?;
    let kw = scope(obj, &["plan_digest"])?;
    m.call_method("_assert_card_permutations", (&cards,), Some(&kw))?;
    let sources = field_values(&images, "source_beat_index")?;
    let builtins = obj.py().import("builtins")?;
    check(
        builtins
            .call_method1("sorted", (&sources,))?
            .eq(PyList::new(obj.py(), 0..16)?)?,
        "manifest images must cover source beats exactly 0..15",
    )?;
    check(
        sources.eq(field_values(&cards, "source_beat_index")?)?,
        "manifest images must follow card sequence order",
    )?;
    unique_fields(
        &images,
        &[
            "artifact_id",
            "storage_key",
            "provider_receipt_digest",
            "generation_nonce",
        ],
        "manifest image",
    )?;
    let strict = PyDict::new(obj.py());
    strict.set_item("strict", true)?;
    for pair in builtins
        .call_method("zip", (&cards, &images), Some(&strict))?
        .try_iter()?
    {
        let pair = pair?;
        let selected = pair.get_item(0)?.getattr("selected_artifact")?;
        let image = pair.get_item(1)?;
        check(
            same(&selected, &image, &["artifact_id"])?
                && attr_eq(&selected, "artifact_digest", &image, "sha256")?,
            "resolved image does not match selected artifact identity",
        )?;
    }
    check(
        obj.getattr("scenes")?
            .eq(m.call_method1("derive_storyboard_scenes_v1", (cards,))?)?,
        "manifest scenes do not match derived scenes",
    )?;
    sealed(
        obj,
        "manifest_digest",
        "derive_storyboard_execution_manifest_digest_v1",
        "manifest_digest does not match execution manifest",
    )
}
#[pyfunction]
fn manifest_binds(
    obj: &Obj<'_>,
    approval: &Obj<'_>,
    draft: &Obj<'_>,
    image_set: &Obj<'_>,
    authority: &Obj<'_>,
) -> PyResult<bool> {
    let paid = match obj.py().import(MOD)?.call_method1(
        "_unwrap_verified_factory_paid_budget_authority_v2",
        (authority,),
    ) {
        Ok(paid) => paid,
        Err(e) if e.is_instance_of::<pyo3::exceptions::PyTypeError>(obj.py()) => return Ok(false),
        Err(e) => return Err(e),
    };
    let scope = ["workspace_id", "run_id", "factory_revision", "plan_digest"];
    Ok(approval
        .call_method1("binds", (draft, image_set))?
        .is_truthy()?
        && paid.getattr("purpose")?.eq("final_production")?
        && same(&paid, obj, &scope)?
        && attr_eq(&paid, "storyboard_draft_digest", draft, "draft_digest")?
        && attr_eq(
            &paid,
            "storyboard_approval_receipt_digest",
            approval,
            "receipt_digest",
        )?
        && paid
            .getattr("storyboard_scene_count")?
            .eq(obj.getattr("scenes")?.len()?)?
        && attr_eq(
            &paid,
            "authority_digest",
            obj,
            "final_production_authority_digest",
        )?
        && same(obj, draft, &scope)?
        && same(obj, draft, &["draft_id"])?
        && attr_eq(obj, "draft_revision", draft, "revision")?
        && attr_eq(obj, "storyboard_draft_digest", draft, "draft_digest")?
        && attr_eq(obj, "image_set_receipt_digest", image_set, "receipt_digest")?
        && attr_eq(
            obj,
            "storyboard_approval_receipt_digest",
            approval,
            "receipt_digest",
        )?
        && same(obj, draft, &["cards"])?)
}

#[pyfunction]
fn image_request<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    if !obj
        .getattr("ares_beat_plan_revision_digest")?
        .eq(&obj.getattr("plan_digest")?)?
    {
        return Err(PyValueError::new_err(
            "ares beat-plan revision digest must equal plan_digest",
        ));
    }
    if (!obj
        .getattr("frame_plan")?
        .getattr("workspace_id")?
        .eq(&obj.getattr("workspace_id")?)?
        || !obj
            .getattr("frame_plan")?
            .getattr("run_id")?
            .eq(&obj.getattr("run_id")?)?
        || !obj
            .getattr("frame_plan")?
            .getattr("beat_index")?
            .eq(&obj.getattr("source_beat_index")?)?
        || !obj
            .getattr("frame_plan")?
            .getattr("provider")?
            .eq(&obj.getattr("provider")?)?
        || !obj
            .getattr("frame_plan")?
            .getattr("model")?
            .eq(&obj.getattr("model")?)?)
    {
        return Err(PyValueError::new_err(
            "frame plan does not match image request scope",
        ));
    }
    if !obj.getattr("operation_key")?.eq(&obj
        .py()
        .import(MOD)?
        .call_method1("derive_storyboard_image_operation_key_v1", (&obj,))?)?
    {
        return Err(PyValueError::new_err(
            "operation_key does not match image request",
        ));
    }
    if !obj
        .getattr("request_digest")?
        .eq(&obj.py().import(MOD)?.call_method1(
            "derive_storyboard_image_provider_request_digest_v1",
            (&obj,),
        )?)?
    {
        return Err(PyValueError::new_err(
            "request_digest does not match image request",
        ));
    }
    if !obj.getattr("expected_artifact_id")?.eq(&obj
        .py()
        .import(MOD)?
        .call_method1("derive_storyboard_image_expected_artifact_id_v1", (&obj,))?)?
    {
        return Err(PyValueError::new_err(
            "expected_artifact_id does not match image request",
        ));
    }
    if !obj.getattr("expected_storage_key")?.eq(&obj
        .py()
        .import(MOD)?
        .call_method1("derive_storyboard_image_expected_storage_key_v1", (&obj,))?)?
    {
        return Err(PyValueError::new_err(
            "expected_storage_key does not match image request",
        ));
    }
    if !obj
        .getattr("execution_request_digest")?
        .eq(&obj.py().import(MOD)?.call_method1(
            "derive_storyboard_image_provider_execution_request_digest_v1",
            (&obj,),
        )?)?
    {
        return Err(PyValueError::new_err(
            "execution_request_digest does not match image request",
        ));
    }
    if !obj
        .getattr("idempotency_key")?
        .eq(&obj.py().import(MOD)?.call_method1(
            "derive_storyboard_image_provider_idempotency_key_v1",
            (&obj,),
        )?)?
    {
        return Err(PyValueError::new_err(
            "idempotency_key does not match image request",
        ));
    }
    Ok(obj.clone())
}
#[pyfunction]
fn scene_request<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.py().import(MOD)?.call_method1(
        "derive_storyboard_scene_video_provider_prompt_v1",
        (&obj.getattr("anchor")?,),
    )?;
    if (!obj
        .getattr("anchor")?
        .getattr("source_beat_index")?
        .eq(&obj.getattr("anchor_image")?.getattr("source_beat_index")?)?
        || !obj
            .getattr("anchor")?
            .getattr("selected_artifact")?
            .getattr("artifact_id")?
            .eq(&obj.getattr("anchor_image")?.getattr("artifact_id")?)?
        || !obj
            .getattr("anchor")?
            .getattr("selected_artifact")?
            .getattr("artifact_digest")?
            .eq(&obj.getattr("anchor_image")?.getattr("artifact_digest")?)?)
    {
        return Err(PyValueError::new_err(
            "anchor image does not match selected artifact",
        ));
    }
    if !obj
        .getattr("duration_ms")?
        .call_method1("__mod__", (&1000,))?
        .eq(&0)?
    {
        return Err(PyValueError::new_err(
            "scene provider duration must use whole seconds",
        ));
    }
    let expected_request_digest = obj
        .py()
        .import(MOD)?
        .call_method1("derive_storyboard_scene_video_request_digest_v1", (&obj,))?;
    if !obj
        .getattr("request_digest")?
        .eq(&expected_request_digest)?
    {
        return Err(PyValueError::new_err(
            "request_digest does not match approved anchor request",
        ));
    }
    if !obj
        .getattr("execution_request_digest")?
        .eq(&obj.py().import(MOD)?.call_method1(
            "derive_storyboard_scene_video_execution_request_digest_v1",
            (&obj,),
        )?)?
    {
        return Err(PyValueError::new_err(
            "execution_request_digest does not match paid provider request",
        ));
    }
    if !obj.getattr("idempotency_key")?.eq(&obj
        .py()
        .import(MOD)?
        .call_method1("derive_storyboard_scene_video_idempotency_key_v1", (&obj,))?)?
    {
        return Err(PyValueError::new_err(
            "idempotency_key does not match scene provider request",
        ));
    }
    Ok(obj.clone())
}
#[pyfunction(signature=(cls,value,*,authority,script_revision,plan_revision,athena_receipt,at_utc,resolver))]
fn mint_image<'p>(
    cls: &Obj<'p>,
    value: &Obj<'p>,
    authority: &Obj<'p>,
    script_revision: &Obj<'p>,
    plan_revision: &Obj<'p>,
    athena_receipt: &Obj<'p>,
    at_utc: &Obj<'p>,
    resolver: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let obj = cls;
    let request = cls.call_method1(
        "model_validate",
        (cls.py()
            .import(MOD)?
            .call_method1("_as_json_dict", (value,))?,),
    )?;
    let resolution = cls.py().import(MOD)?.call_method1(
        "_unwrap_verified_factory_paid_budget_resolution_v2",
        (&authority,),
    )?;
    let paid_authority = resolution.getattr("paid_budget_authority")?;
    let profile = resolution.getattr("cost_profile")?;
    if (!(script_revision.is_instance(&cls.py().import(MOD)?.getattr("AresScriptRevisionV1")?)?)
        || !(plan_revision
            .is_instance(&cls.py().import(MOD)?.getattr("AresBeatPlanRevisionV1")?)?))
    {
        return Err(pyo3::exceptions::PyTypeError::new_err(
            "image execution requires validated Ares revisions",
        ));
    }
    let athena = cls
        .py()
        .import(MOD)?
        .getattr("AthenaFramePlanReceiptV1")?
        .call_method1("model_validate", (&athena_receipt,))?;
    if (!(profile
        .call_method1("is_valid_at", (&at_utc,))?
        .is_truthy()?)
        || !(resolution
            .getattr("approval_receipt")?
            .call_method(
                "authorizes",
                (&paid_authority,),
                Some(&{
                    let opt = PyDict::new(cls.py());
                    opt.set_item("at_utc", &at_utc)?;
                    opt.set_item("resolver", &resolver)?;
                    opt
                }),
            )?
            .is_truthy()?))
    {
        return Err(PyValueError::new_err(
            "image execution requires current durable approval",
        ));
    }
    if (!(plan_revision
        .call_method1("binds_script_revision", (&script_revision,))?
        .is_truthy()?)
        || !script_revision
            .getattr("workspace_id")?
            .eq(&request.getattr("workspace_id")?)?
        || !script_revision
            .getattr("run_id")?
            .eq(&request.getattr("run_id")?)?
        || !script_revision
            .getattr("factory_revision")?
            .eq(&request.getattr("factory_revision")?)?
        || !request
            .getattr("ares_script_revision_digest")?
            .eq(&script_revision.getattr("revision_digest")?)?
        || !request
            .getattr("ares_beat_plan_revision_digest")?
            .eq(&plan_revision.getattr("revision_digest")?)?
        || !request
            .getattr("plan_digest")?
            .eq(&plan_revision.getattr("revision_digest")?)?
        || !cls
            .py()
            .import("builtins")?
            .call_method1(
                "len",
                (&plan_revision.getattr("beat_plan")?.getattr("beats")?,),
            )?
            .eq(&16)?
        || !plan_revision
            .getattr("beat_plan")?
            .getattr("beats")?
            .get_item(&request.getattr("source_beat_index")?)?
            .getattr("beat_index")?
            .eq(&request.getattr("source_beat_index")?)?)
    {
        return Err(PyValueError::new_err(
            "image request does not bind the current Ares revision pair",
        ));
    }
    if (!athena
        .getattr("workspace_id")?
        .eq(&request.getattr("workspace_id")?)?
        || !athena.getattr("run_id")?.eq(&request.getattr("run_id")?)?
        || !athena
            .getattr("script_revision_digest")?
            .eq(&script_revision.getattr("revision_digest")?)?
        || !athena
            .getattr("beat_plan_digest")?
            .eq(&plan_revision.getattr("beat_plan")?.getattr("plan_digest")?)?
        || !athena
            .getattr("beat_plan_revision_digest")?
            .eq(&plan_revision.getattr("revision_digest")?)?
        || !athena
            .getattr("receipt_digest")?
            .eq(&request.getattr("athena_frame_plan_receipt_digest")?)?
        || !athena
            .getattr("frame_plans")?
            .get_item(&request.getattr("source_beat_index")?)?
            .eq(&request.getattr("frame_plan")?)?)
    {
        return Err(PyValueError::new_err(
            "image request does not bind the exact Athena frame plan",
        ));
    }
    if (!matches!(
        paid_authority
            .getattr("purpose")?
            .extract::<String>()?
            .as_str(),
        "storyboard_draft" | "storyboard_regen"
    ) || !paid_authority
        .getattr("purpose")?
        .eq(&request.getattr("purpose")?)?
        || !paid_authority
            .getattr("workspace_id")?
            .eq(&request.getattr("workspace_id")?)?
        || !paid_authority
            .getattr("run_id")?
            .eq(&request.getattr("run_id")?)?
        || !paid_authority
            .getattr("factory_revision")?
            .eq(&request.getattr("factory_revision")?)?
        || !paid_authority
            .getattr("authority_digest")?
            .eq(&request.getattr("paid_budget_authority_digest")?)?
        || !paid_authority
            .getattr("image_source_beat_indices")?
            .contains(&request.getattr("source_beat_index")?)?
        || (paid_authority.getattr("purpose")?.eq(&"storyboard_draft")?
            && !paid_authority.getattr("plan_digest")?.is_none())
        || (paid_authority.getattr("purpose")?.eq(&"storyboard_regen")?
            && !paid_authority
                .getattr("plan_digest")?
                .eq(&request.getattr("plan_digest")?)?))
    {
        return Err(PyValueError::new_err(
            "image request does not match paid image authority",
        ));
    }
    let operation = profile.getattr("operations")?.getattr("image")?;
    if (!request
        .getattr("provider")?
        .eq(&operation.getattr("provider")?)?
        || !request.getattr("model")?.eq(&operation.getattr("model")?)?
        || !request
            .getattr("cost_profile_digest")?
            .eq(&profile.getattr("profile_digest")?)?
        || !request
            .getattr("pricing_policy_revision")?
            .eq(&profile.getattr("pricing_policy_revision")?)?)
    {
        return Err(PyValueError::new_err(
            "image provider/model does not match current cost profile",
        ));
    }
    let expected_nonce = cls.py().import(MOD)?.call_method(
        "derive_storyboard_image_generation_nonce_v1",
        (),
        Some(&{
            let opt = PyDict::new(cls.py());
            opt.set_item(
                "authority_idempotency_key",
                &paid_authority.getattr("idempotency_key")?,
            )?;
            opt.set_item("purpose", &paid_authority.getattr("purpose")?)?;
            opt.set_item("source_beat_index", &request.getattr("source_beat_index")?)?;
            opt
        }),
    )?;
    if !request.getattr("generation_nonce")?.eq(&expected_nonce)? {
        return Err(PyValueError::new_err(
            "generation_nonce does not match the paid image slot",
        ));
    }
    crate::storyboard_capabilities::mint(crate::storyboard_capabilities::IMAGE, &request)
}
#[pyfunction(signature=(obj,manifest,paid_authority,cost_profile,*,at_utc))]
fn bind_scene_authority<'p>(
    obj: &Obj<'p>,
    manifest: &Obj<'p>,
    paid_authority: &Obj<'p>,
    cost_profile: &Obj<'p>,
    at_utc: &Obj<'p>,
) -> PyResult<bool> {
    let scenes = manifest.getattr("scenes")?;
    let index = obj.getattr("scene_sequence_index")?;
    if index.ge(scenes.len()?)? {
        return Ok(false);
    }
    let scene = scenes.get_item(index)?;
    let anchor_source = scene.getattr("source_beat_indices")?.get_item(0)?;
    let lookup = |items: Obj<'p>| -> PyResult<Obj<'p>> {
        let keyed = PyDict::new(obj.py());
        for item in items.try_iter()? {
            let item = item?;
            keyed.set_item(item.getattr("source_beat_index")?, &item)?;
        }
        keyed.as_any().get_item(&anchor_source)
    };
    let anchor_card = lookup(manifest.getattr("cards")?)?;
    let anchor_image = lookup(manifest.getattr("images")?)?;
    let data = scope(
        &anchor_card,
        &[
            "source_beat_index",
            "beat_identity_digest",
            "prompt_override",
            "crop_mode",
            "focal_x_basis_points",
            "focal_y_basis_points",
            "motion_note",
            "selected_artifact",
        ],
    )?;
    let expected_anchor = obj
        .py()
        .import(MOD)?
        .getattr("StoryboardSceneVideoAnchorV1")?
        .call_method1("model_validate", (data,))?;
    let video_operation = cost_profile.getattr("operations")?.getattr("video")?;
    Ok((paid_authority.getattr("purpose")?.eq(&"final_production")?
        && paid_authority
            .getattr("workspace_id")?
            .eq(&manifest.getattr("workspace_id")?)?
        && paid_authority
            .getattr("run_id")?
            .eq(&manifest.getattr("run_id")?)?
        && paid_authority
            .getattr("factory_revision")?
            .eq(&manifest.getattr("factory_revision")?)?
        && paid_authority
            .getattr("plan_digest")?
            .eq(&manifest.getattr("plan_digest")?)?
        && paid_authority
            .getattr("storyboard_draft_digest")?
            .eq(&manifest.getattr("storyboard_draft_digest")?)?
        && paid_authority
            .getattr("storyboard_approval_receipt_digest")?
            .eq(&manifest.getattr("storyboard_approval_receipt_digest")?)?
        && paid_authority.getattr("storyboard_scene_count")?.eq(&obj
            .py()
            .import("builtins")?
            .call_method1("len", (&manifest.getattr("scenes")?,))?)?
        && paid_authority
            .getattr("authority_digest")?
            .eq(&manifest.getattr("final_production_authority_digest")?)?
        && cost_profile.getattr("all_beat_count")?.eq(&16)?
        && !cost_profile.getattr("purpose_policies")?.is_none()
        && cost_profile
            .getattr("profile_digest")?
            .eq(&paid_authority.getattr("cost_profile_digest")?)?
        && cost_profile
            .getattr("pricing_policy_revision")?
            .eq(&paid_authority.getattr("pricing_policy_revision")?)?
        && cost_profile
            .getattr("currency")?
            .eq(&paid_authority.getattr("currency")?)?
        && cost_profile
            .call_method1("is_valid_at", (&at_utc,))?
            .is_truthy()?
        && cost_profile
            .call_method1(
                "worst_case_cost_microunits",
                (&paid_authority.getattr("paid_calls")?,),
            )?
            .eq(&paid_authority.getattr("max_total_cost_microunits")?)?
        && obj
            .getattr("provider")?
            .eq(&video_operation.getattr("provider")?)?
        && obj
            .getattr("model")?
            .eq(&video_operation.getattr("model")?)?
        && obj
            .getattr("cost_profile_digest")?
            .eq(&cost_profile.getattr("profile_digest")?)?
        && obj
            .getattr("pricing_policy_revision")?
            .eq(&cost_profile.getattr("pricing_policy_revision")?)?
        && video_operation.getattr("billing_unit")?.eq(&"second")?
        && obj
            .getattr("duration_ms")?
            .call_method1("__floordiv__", (&1000,))?
            .le(&video_operation.getattr("max_units_per_operation")?)?
        && obj
            .getattr("workspace_id")?
            .eq(&manifest.getattr("workspace_id")?)?
        && obj.getattr("run_id")?.eq(&manifest.getattr("run_id")?)?
        && obj
            .getattr("factory_revision")?
            .eq(&manifest.getattr("factory_revision")?)?
        && obj
            .getattr("plan_digest")?
            .eq(&manifest.getattr("plan_digest")?)?
        && obj
            .getattr("storyboard_execution_manifest_digest")?
            .eq(&manifest.getattr("manifest_digest")?)?
        && obj
            .getattr("final_production_authority_digest")?
            .eq(&paid_authority.getattr("authority_digest")?)?
        && obj.getattr("scene_id")?.eq(&scene.getattr("scene_id")?)?
        && obj
            .getattr("scene_digest")?
            .eq(&scene.getattr("scene_digest")?)?
        && obj
            .getattr("duration_ms")?
            .eq(&obj.py().import("builtins")?.call_method1(
                "max",
                (
                    &4000,
                    &scene
                        .getattr("duration_ms")?
                        .call_method1("__add__", (&999,))?
                        .call_method1("__floordiv__", (&1000,))?
                        .call_method1("__mul__", (&1000,))?,
                ),
            )?)?
        && obj.getattr("anchor")?.eq(&expected_anchor)?
        && obj.getattr("anchor_image")?.eq(&anchor_image)?))
}
#[pyfunction(signature=(cls,value,*,manifest,authority,at_utc,resolver))]
fn mint_scene<'p>(
    cls: &Obj<'p>,
    value: &Obj<'p>,
    manifest: &Obj<'p>,
    authority: &Obj<'p>,
    at_utc: &Obj<'p>,
    resolver: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let m = cls.py().import(MOD)?;
    let request = cls.call_method1(
        "model_validate",
        (m.call_method1("_as_json_dict", (value,))?,),
    )?;
    let resolution = m
        .call_method1(
            "_unwrap_verified_factory_paid_budget_resolution_v2",
            (authority,),
        )
        .map_err(|e| {
            if e.is_instance_of::<pyo3::exceptions::PyTypeError>(cls.py()) {
                pyo3::exceptions::PyTypeError::new_err(
                    "scene request requires VerifiedFactoryPaidBudgetAuthorityV2",
                )
            } else {
                e
            }
        })?;
    let paid = resolution.getattr("paid_budget_authority")?;
    check(bind_scene_authority(&request,manifest,&paid,&resolution.getattr("cost_profile")?,at_utc)?,"scene request anchor image, manifest, paid authority, audio mode, cost profile digest, pricing policy revision, or output profile does not bind")?;
    check(
        authorizes(
            &resolution.getattr("approval_receipt")?,
            &paid,
            at_utc,
            resolver,
        )?
        .is_truthy()?,
        "scene provider call requires current durable approval",
    )?;
    crate::storyboard_capabilities::mint(crate::storyboard_capabilities::SCENE, &request)
}
#[pyfunction]
fn history_bind_completed_paid_operation<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let resolution = obj.getattr("resolution")?;
    let authority = resolution.getattr("paid_budget_authority")?;
    let approval = resolution.getattr("approval_receipt")?;
    let profile = resolution.getattr("cost_profile")?;
    let operation_profile = obj.py().import("builtins")?.call_method1(
        "getattr",
        (&profile.getattr("operations")?, &obj.getattr("operation")?),
    )?;
    obj.call_method1(
        "_bind_historical_resolution",
        (&authority, &profile, &operation_profile),
    )?;
    obj.call_method1("_bind_historical_operation_scope", (&authority,))?;
    obj.call_method1("_bind_historical_timeline", (&approval, &profile))?;
    obj.call_method0("_bind_historical_output")?;
    Ok(obj.clone())
}
#[pyfunction]
fn history_bind_historical_resolution<'p>(
    obj: &Obj<'p>,
    authority: &Obj<'p>,
    profile: &Obj<'p>,
    operation_profile: &Obj<'p>,
) -> PyResult<()> {
    if (!obj
        .getattr("workspace_id")?
        .eq(&authority.getattr("workspace_id")?)?
        || !obj.getattr("run_id")?.eq(&authority.getattr("run_id")?)?
        || !obj
            .getattr("factory_revision")?
            .eq(&authority.getattr("factory_revision")?)?
        || !obj.getattr("purpose")?.eq(&authority.getattr("purpose")?)?
        || !obj
            .getattr("paid_budget_authority_digest")?
            .eq(&authority.getattr("authority_digest")?)?
        || !obj
            .getattr("cost_profile_digest")?
            .eq(&profile.getattr("profile_digest")?)?
        || !obj
            .getattr("pricing_policy_revision")?
            .eq(&profile.getattr("pricing_policy_revision")?)?
        || !obj
            .getattr("provider")?
            .eq(&operation_profile.getattr("provider")?)?
        || !obj
            .getattr("model")?
            .eq(&operation_profile.getattr("model")?)?)
    {
        return Err(PyValueError::new_err(
            "historical evidence does not bind paid resolution",
        ));
    }
    Ok(())
}
#[pyfunction]
fn history_bind_historical_operation_scope<'p>(obj: &Obj<'p>, authority: &Obj<'p>) -> PyResult<()> {
    if obj.getattr("operation")?.eq(&"image")? {
        obj.call_method1("_bind_historical_image_scope", (&authority,))?;
        return Ok(());
    }
    if obj.getattr("operation")?.eq(&"video")? {
        obj.call_method1("_bind_historical_video_scope", (&authority,))?;
        return Ok(());
    }
    if obj.getattr("operation")?.eq(&"voice")? {
        if (!authority.getattr("purpose")?.eq(&"final_production")?
            || obj.getattr("source_index")?.is_none())
        {
            return Err(PyValueError::new_err(
                "historical voice evidence is outside paid scope",
            ));
        }
        return Ok(());
    }
    if obj.getattr("operation")?.eq(&"script")? {
        if (!authority.getattr("purpose")?.eq(&"storyboard_draft")?
            || !obj.getattr("source_index")?.is_none())
        {
            return Err(PyValueError::new_err(
                "historical script evidence is outside paid scope",
            ));
        }
        return Ok(());
    }
    if (!authority.getattr("purpose")?.eq(&"final_production")?
        || !obj.getattr("source_index")?.is_none())
    {
        return Err(PyValueError::new_err(
            "historical render evidence is outside paid scope",
        ));
    }
    Ok(())
}
#[pyfunction]
fn history_bind_historical_image_scope<'p>(obj: &Obj<'p>, authority: &Obj<'p>) -> PyResult<()> {
    if (!matches!(
        authority.getattr("purpose")?.extract::<String>()?.as_str(),
        "storyboard_draft" | "storyboard_regen"
    ) || obj.getattr("source_index")?.is_none()
        || !authority
            .getattr("image_source_beat_indices")?
            .contains(&obj.getattr("source_index")?)?)
    {
        return Err(PyValueError::new_err(
            "historical image evidence is outside paid scope",
        ));
    }
    Ok(())
}
#[pyfunction]
fn history_bind_historical_video_scope<'p>(obj: &Obj<'p>, authority: &Obj<'p>) -> PyResult<()> {
    if (!authority.getattr("purpose")?.eq(&"final_production")?
        || authority.getattr("storyboard_scene_count")?.is_none()
        || obj.getattr("source_index")?.is_none()
        || obj
            .getattr("source_index")?
            .ge(&authority.getattr("storyboard_scene_count")?)?)
    {
        return Err(PyValueError::new_err(
            "historical video evidence is outside paid scope",
        ));
    }
    Ok(())
}
#[pyfunction]
fn history_bind_historical_timeline<'p>(
    obj: &Obj<'p>,
    approval: &Obj<'p>,
    profile: &Obj<'p>,
) -> PyResult<()> {
    let reserved = obj
        .py()
        .import(MOD)?
        .call_method1("_parse_utc", (&obj.getattr("reserved_at_utc")?,))?;
    let provider_result_recorded = obj.py().import(MOD)?.call_method1(
        "_parse_utc",
        (&obj.getattr("provider_result_recorded_at_utc")?,),
    )?;
    let completed = obj
        .py()
        .import(MOD)?
        .call_method1("_parse_utc", (&obj.getattr("completed_at_utc")?,))?;
    if !((obj
        .py()
        .import(MOD)?
        .call_method1("_parse_utc", (&approval.getattr("approved_at_utc")?,))?
        .le(&reserved)?
        && reserved.lt(&obj
            .py()
            .import(MOD)?
            .call_method1("_parse_utc", (&approval.getattr("expires_at_utc")?,))?)?)
        && profile
            .call_method1("is_valid_at", (&obj.getattr("reserved_at_utc")?,))?
            .is_truthy()?)
    {
        return Err(PyValueError::new_err(
            "historical operation was not reserved in valid windows",
        ));
    }
    if (!approval.getattr("revoked_at_utc")?.is_none()
        && reserved.ge(&obj
            .py()
            .import(MOD)?
            .call_method1("_parse_utc", (&approval.getattr("revoked_at_utc")?,))?)?)
    {
        return Err(PyValueError::new_err(
            "historical operation was reserved after revocation",
        ));
    }
    if !(reserved.le(&provider_result_recorded)? && provider_result_recorded.le(&completed)?) {
        return Err(PyValueError::new_err(
            "historical result/claim timestamps are out of order",
        ));
    }
    Ok(())
}
#[pyfunction]
fn history_bind_historical_output<'p>(obj: &Obj<'p>) -> PyResult<()> {
    if !obj
        .getattr("provider_result_output_digest")?
        .eq(&obj.getattr("completed_claim_output_digest")?)?
    {
        return Err(PyValueError::new_err(
            "leaf result and completed claim output must be identical",
        ));
    }
    if !obj
        .getattr("evidence_digest")?
        .eq(&obj.py().import(MOD)?.call_method1(
            "derive_factory_paid_operation_historical_evidence_digest_v2",
            (&obj,),
        )?)?
    {
        return Err(PyValueError::new_err(
            "evidence_digest does not match historical operation",
        ));
    }
    Ok(())
}
#[pyfunction(signature=(cls,value,*,resolver))]
fn historyfrom_verified<'p>(
    cls: &Obj<'p>,
    value: &Obj<'p>,
    resolver: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let data = cls
        .py()
        .import(MOD)?
        .call_method1("_as_json_dict", (value,))?;
    let evidence = cls.call_method1("model_validate", (data,))?;
    let fields = scope(
        &evidence,
        &[
            "evidence_id",
            "evidence_digest",
            "workspace_id",
            "run_id",
            "factory_revision",
            "purpose",
            "operation",
            "source_index",
            "paid_budget_authority_digest",
            "cost_profile_digest",
            "pricing_policy_revision",
            "provider",
            "model",
            "operation_key",
            "execution_request_digest",
            "provider_operation_id",
            "provider_binding_receipt_digest",
            "provider_result_receipt_id",
            "provider_result_receipt_digest",
            "provider_result_output_digest",
            "provider_result_recorded_at_utc",
            "completed_claim_output_digest",
            "reserved_at_utc",
            "completed_at_utc",
        ],
    )?;
    check(
        resolver
            .call_method("is_verified_completed_operation", (), Some(&fields))?
            .is_truthy()?,
        "historical evidence resolver did not verify completed operation",
    )?;
    crate::storyboard_capabilities::mint(crate::storyboard_capabilities::HISTORICAL, &evidence)
}

fn strict_pairs<'p>(left: &Obj<'p>, right: &Obj<'p>) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(left.py());
    kw.set_item("strict", true)?;
    left.py()
        .import("builtins")?
        .call_method("zip", (left, right), Some(&kw))
}
#[pyfunction]
fn image_set<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    for method in [
        "_bind_complete_image_order",
        "_bind_unique_image_fields",
        "_bind_complete_provider_receipts",
    ] {
        obj.call_method0(method)?;
    }
    let current = obj.call_method0("_current_authority_receipts")?;
    let receipts = current.get_item(0)?;
    obj.call_method1("_bind_current_authority_sources", (&receipts,))?;
    obj.call_method1("_bind_image_set_lineage", (receipts, current.get_item(1)?))?;
    obj.call_method0("_bind_image_set_completion")?;
    Ok(obj.clone())
}
#[pyfunction]
fn image_order(obj: &Obj<'_>) -> PyResult<()> {
    check(
        field_values(&obj.getattr("images")?, "source_beat_index")?
            .eq(PyList::new(obj.py(), 0..16)?)?,
        "images must cover source beats exactly 0..15 in order",
    )
}
#[pyfunction]
fn image_unique(obj: &Obj<'_>) -> PyResult<()> {
    unique_fields(
        &obj.getattr("images")?,
        &[
            "artifact_id",
            "storage_key",
            "provider_receipt_digest",
            "generation_nonce",
        ],
        "image",
    )
}
#[pyfunction]
fn image_receipts(obj: &Obj<'_>) -> PyResult<()> {
    let receipts = obj.getattr("provider_receipts")?;
    let requests = field_values(&receipts, "request")?;
    check(
        field_values(&requests, "source_beat_index")?.eq(PyList::new(obj.py(), 0..16)?)?,
        "provider receipts must cover source beats exactly 0..15 in order",
    )?;
    unique_fields(
        &receipts,
        &["provider_task_id", "receipt_digest"],
        "provider receipt",
    )?;
    unique_fields(
        &requests,
        &[
            "operation_key",
            "request_digest",
            "execution_request_digest",
            "idempotency_key",
            "generation_nonce",
        ],
        "provider receipt",
    )?;
    unique_fields(
        &receipts,
        &["artifact_id", "storage_key"],
        "provider receipt",
    )?;
    for pair in strict_pairs(&obj.getattr("images")?, &receipts)?.try_iter()? {
        let pair = pair?;
        obj.call_method1(
            "_bind_image_provider_projection",
            (pair.get_item(0)?, pair.get_item(1)?),
        )?;
    }
    Ok(())
}
#[pyfunction]
fn image_projection(obj: &Obj<'_>, image: &Obj<'_>, receipt: &Obj<'_>) -> PyResult<()> {
    let req = receipt.getattr("request")?;
    check(
        same(image, &req, &["source_beat_index"])?
            && same(
                image,
                receipt,
                &[
                    "artifact_id",
                    "storage_key",
                    "sha256",
                    "mime",
                    "width",
                    "height",
                ],
            )?
            && attr_eq(image, "provider_receipt_digest", receipt, "receipt_digest")?
            && attr_eq(
                image,
                "frame_plan_digest",
                &req.getattr("frame_plan")?,
                "plan_digest",
            )?
            && same(image, &req, &["generation_nonce"])?
            && same(
                &req,
                obj,
                &["workspace_id", "run_id", "factory_revision", "plan_digest"],
            )?,
        "image does not match provider receipt projection",
    )
}
#[pyfunction]
fn current_image_receipts<'p>(
    obj: &Obj<'p>,
) -> PyResult<(Bound<'p, pyo3::types::PyTuple>, Obj<'p>)> {
    let receipts = PyList::empty(obj.py());
    let purposes = pyo3::types::PySet::empty(obj.py())?;
    for receipt in obj.getattr("provider_receipts")?.try_iter()? {
        let receipt = receipt?;
        let req = receipt.getattr("request")?;
        if same(&req, obj, &["paid_budget_authority_digest"])? {
            receipts.append(&receipt)?;
            purposes.add(req.getattr("purpose")?)?;
        }
    }
    check(
        !receipts.is_empty() && purposes.len() == 1,
        "image set current paid authority output is ambiguous",
    )?;
    Ok((receipts.to_tuple(), purposes.call_method0("pop")?))
}
#[pyfunction]
fn image_sources(obj: &Obj<'_>, current_receipts: &Obj<'_>) -> PyResult<()> {
    let requests = field_values(current_receipts, "request")?;
    check(
        field_values(&requests, "source_beat_index")?
            .to_tuple()
            .eq(obj.getattr("paid_source_beat_indices")?)?,
        "paid_source_beat_indices must equal current authority receipts",
    )
}
#[pyfunction]
fn image_lineage(
    obj: &Obj<'_>,
    current_receipts: &Obj<'_>,
    current_purpose: &Obj<'_>,
) -> PyResult<()> {
    let sources = obj.getattr("paid_source_beat_indices")?;
    let prior = obj.getattr("previous_image_set_receipt_digest")?;
    if current_purpose.eq("storyboard_draft")? {
        check(
            current_receipts.len()? == 16,
            "storyboard_draft image set requires all 16 current authority receipts",
        )?;
        check(
            sources.eq(PyList::new(obj.py(), 0..16)?.to_tuple())? && prior.is_none(),
            "initial image set cannot carry prior regen lineage",
        )?;
    }
    if current_purpose.eq("storyboard_regen")? {
        let builtins = obj.py().import("builtins")?;
        check(
            !prior.is_none()
                && builtins
                    .call_method1("sorted", (&sources,))?
                    .cast::<PyList>()?
                    .to_tuple()
                    .eq(&sources)?
                && builtins.call_method1("set", (&sources,))?.len()? == sources.len()?,
            "regen image set requires exact prior lineage and paid subset",
        )?;
        for receipt in current_receipts.try_iter()? {
            check(
                receipt?
                    .getattr("request")?
                    .getattr("purpose")?
                    .eq("storyboard_regen")?,
                "regen image set contains mismatched current receipts",
            )?;
        }
    }
    Ok(())
}
#[pyfunction]
fn image_completion(obj: &Obj<'_>) -> PyResult<()> {
    let completed = utc(&obj.getattr("completed_at_utc")?)?;
    let times = PyList::empty(obj.py());
    for receipt in obj.getattr("provider_receipts")?.try_iter()? {
        times.append(utc(&receipt?.getattr("completed_at_utc")?)?)?;
    }
    check(
        !completed.lt(obj.py().import("builtins")?.call_method1("max", (times,))?)?,
        "completed_at_utc precedes a provider receipt",
    )?;
    sealed(
        obj,
        "receipt_digest",
        "derive_storyboard_image_set_receipt_digest_v1",
        "receipt_digest does not match storyboard image set",
    )?;
    Ok(())
}
#[pyfunction(signature=(obj,authority,operation_proofs,*,previous_image_set=None))]
fn paid_images<'p>(
    obj: &Obj<'p>,
    authority: &Obj<'p>,
    operation_proofs: &Obj<'p>,
    previous_image_set: Option<&Obj<'p>>,
) -> PyResult<bool> {
    let py = obj.py();
    let previous = previous_image_set
        .cloned()
        .unwrap_or_else(|| py.None().into_bound(py));
    let resolution = py.import(MOD)?.call_method1(
        "_resolve_terminal_paid_budget_resolution_v2",
        (authority, operation_proofs),
    )?;
    if resolution.is_none() {
        return Ok(false);
    }
    let paid = resolution.getattr("paid_budget_authority")?;
    if !obj
        .call_method1("_binds_paid_image_authority", (&paid, operation_proofs))?
        .is_truthy()?
        || !obj
            .call_method1("_binds_paid_image_lineage", (&paid, &previous))?
            .is_truthy()?
        || !obj
            .call_method1("_binds_paid_image_receipts", (&paid, operation_proofs))?
            .is_truthy()?
    {
        return Ok(false);
    }
    if paid.getattr("purpose")?.eq("storyboard_draft")? {
        obj.call_method1("_binds_all_initial_image_receipts", (paid,))?
            .extract()
    } else {
        obj.call_method1("_binds_unchanged_regen_images", (previous,))?
            .extract()
    }
}
#[pyfunction]
fn paid_image_authority(
    obj: &Obj<'_>,
    paid_authority: &Obj<'_>,
    operation_proofs: &Obj<'_>,
) -> PyResult<bool> {
    let p = paid_authority.getattr("purpose")?;
    let sources = obj.getattr("paid_source_beat_indices")?;
    Ok((p.eq("storyboard_draft")? || p.eq("storyboard_regen")?)
        && same(
            paid_authority,
            obj,
            &["workspace_id", "run_id", "factory_revision"],
        )?
        && attr_eq(
            paid_authority,
            "authority_digest",
            obj,
            "paid_budget_authority_digest",
        )?
        && paid_authority
            .getattr("image_source_beat_indices")?
            .eq(&sources)?
        && operation_proofs.len()? == sources.len()?)
}
#[pyfunction]
fn paid_image_lineage(
    obj: &Obj<'_>,
    paid_authority: &Obj<'_>,
    previous_image_set: &Obj<'_>,
) -> PyResult<bool> {
    if paid_authority.getattr("purpose")?.eq("storyboard_draft")? {
        return Ok(paid_authority.getattr("plan_digest")?.is_none()
            && previous_image_set.is_none()
            && obj.getattr("previous_image_set_receipt_digest")?.is_none()
            && obj
                .getattr("paid_source_beat_indices")?
                .eq(PyList::new(obj.py(), 0..16)?.to_tuple())?);
    }
    Ok(!previous_image_set.is_none()
        && same(paid_authority, obj, &["plan_digest"])?
        && attr_eq(
            obj,
            "previous_image_set_receipt_digest",
            previous_image_set,
            "receipt_digest",
        )?
        && same(
            previous_image_set,
            obj,
            &["workspace_id", "run_id", "factory_revision", "plan_digest"],
        )?)
}
#[pyfunction]
fn paid_image_receipts(
    obj: &Obj<'_>,
    paid_authority: &Obj<'_>,
    operation_proofs: &Obj<'_>,
) -> PyResult<bool> {
    let keyed = PyDict::new(obj.py());
    for receipt in obj.getattr("provider_receipts")?.try_iter()? {
        let receipt = receipt?;
        keyed.set_item(
            receipt.getattr("request")?.getattr("source_beat_index")?,
            &receipt,
        )?;
    }
    let m = obj.py().import(MOD)?;
    for pair in
        strict_pairs(&obj.getattr("paid_source_beat_indices")?, operation_proofs)?.try_iter()?
    {
        let pair = pair?;
        let receipt = keyed.as_any().get_item(pair.get_item(0)?)?;
        let req = receipt.getattr("request")?;
        if !attr_eq(
            &req,
            "paid_budget_authority_digest",
            paid_authority,
            "authority_digest",
        )? || !same(&req, paid_authority, &["purpose"])?
            || !m
                .call_method1(
                    "_image_receipt_binds_operation_proof_v2",
                    (receipt, pair.get_item(1)?),
                )?
                .is_truthy()?
        {
            return Ok(false);
        }
    }
    Ok(true)
}
#[pyfunction]
fn initial_images(obj: &Obj<'_>, paid_authority: &Obj<'_>) -> PyResult<bool> {
    for receipt in obj.getattr("provider_receipts")?.try_iter()? {
        let req = receipt?.getattr("request")?;
        if !attr_eq(
            &req,
            "paid_budget_authority_digest",
            paid_authority,
            "authority_digest",
        )? || !req.getattr("purpose")?.eq("storyboard_draft")?
        {
            return Ok(false);
        }
    }
    Ok(true)
}
#[pyfunction]
fn unchanged_images(obj: &Obj<'_>, previous_image_set: &Obj<'_>) -> PyResult<bool> {
    let paid = obj.getattr("paid_source_beat_indices")?;
    for source in 0..16 {
        if !paid.contains(source)? {
            for field in ["images", "provider_receipts"] {
                if !obj
                    .getattr(field)?
                    .get_item(source)?
                    .eq(previous_image_set.getattr(field)?.get_item(source)?)?
                {
                    return Ok(false);
                }
            }
        }
    }
    Ok(true)
}
