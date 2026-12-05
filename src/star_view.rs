use crate::{
    classes::instance_method,
    typed_fields::{field_method, imports, model_with_validators, schema, FieldMethod},
};
use pyo3::{
    exceptions::PyValueError,
    prelude::*,
    types::{PyDict, PyList, PySet, PyTuple},
};
type Obj<'p> = Bound<'p, PyAny>;
const MOD: &str = "hiob_contracts.star_reels_view_v1";
fn check(ok: bool, msg: &str) -> PyResult<()> {
    if ok {
        Ok(())
    } else {
        Err(PyValueError::new_err(msg.to_owned()))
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
fn seal(obj: &Obj<'_>, field: &str, error: &str) -> PyResult<()> {
    let py = obj.py();
    let opts = PyDict::new(py);
    opts.set_item("mode", "json")?;
    let body = obj.call_method("model_dump", (), Some(&opts))?;
    let digest = body.call_method1("pop", (field,))?;
    check(
        digest.eq(py
            .import(MOD)?
            .call_method1("canonical_contract_digest_v1", (body,))?)?,
        error,
    )
}
#[pyfunction]
fn paired_lanes<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(
        obj.getattr("image")?.eq(obj.getattr("voice")?)?,
        "all-beat paid lanes must have equal image and voice counts",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn paid_lanes<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let count = obj.getattr("all_beat_count")?;
    for field in ["image", "video", "voice"] {
        check(
            obj.getattr(field)?.eq(&count)?,
            "all-beat paid lanes must match all_beat_count",
        )?;
    }
    let set = obj.getattr("beat_artifact_set_receipt")?;
    check(
        set.is_none()
            || (set.getattr("expected_beat_count")?.eq(&count)?
                && same(&set, obj, &["paid_budget_authority_digest"])?),
        "ready artifact count does not match paid budget",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn https(_cls: &Obj<'_>, value: &str) -> PyResult<String> {
    check(
        value.starts_with("https://"),
        "output_url must be durable HTTPS",
    )?;
    Ok(value.to_owned())
}
#[pyfunction]
fn ready<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = PyDict::new(obj.py());
    for lane in ["script", "image", "voice", "render"] {
        d.set_item(lane, 1)?;
    }
    check(
        obj.getattr("provider_attempts")?
            .call_method0("model_dump")?
            .eq(d)?,
        "ready receipt requires exactly one attempt each",
    )?;
    check(
        same(
            &obj.getattr("render_receipt")?,
            obj,
            &["workspace_id", "run_id"],
        )?,
        "render receipt scope mismatch",
    )?;
    seal(obj, "receipt_digest", "ready receipt digest mismatch")?;
    Ok(obj.clone())
}
#[pyfunction]
fn render_seal<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    seal(obj, "receipt_digest", "render receipt digest mismatch")?;
    Ok(obj.clone())
}
#[pyfunction]
fn carrier_gate<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(
        obj.getattr("execution_manifest_digest")?.is_none()
            || !obj.getattr("approval_receipt_digest")?.is_none(),
        "execution manifest requires approval receipt",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn derive_star_product_lock_review_digest_v1(draft: &Obj<'_>) -> PyResult<String> {
    let py = draft.py();
    let data = PyDict::new(py);
    data.set_item("contract_version", "StarProductLockReviewDigest.v1")?;
    for field in [
        "workspace_id",
        "run_id",
        "compile_request_digest",
        "draft_digest",
    ] {
        data.set_item(field, draft.getattr(field)?)?;
    }
    py.import(MOD)?
        .call_method1("canonical_contract_digest_v1", (data,))?
        .extract()
}
#[pyfunction]
fn derive_factory_storyboard_carrier_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    let py = value.py();
    let m = py.import(MOD)?;
    let data = PyDict::new(py);
    let payload = if value.is_instance(&m.getattr("BaseModel")?)? {
        let opts = PyDict::new(py);
        opts.set_item("mode", "json")?;
        value.call_method("model_dump", (), Some(&opts))?
    } else {
        py.import("builtins")?.call_method1("dict", (value,))?
    };
    data.set_item("purpose", "factory-storyboard-carrier.v1")?;
    data.set_item("carrier", payload)?;
    m.call_method1("canonical_contract_digest_v1", (data,))?
        .extract()
}
fn excluding(value: &Obj<'_>, field: &str) -> PyResult<String> {
    let py = value.py();
    let options = PyDict::new(py);
    options.set_item("exclude", PySet::new(py, [field])?)?;
    py.import(MOD)?
        .call_method("canonical_contract_digest_v1", (value,), Some(&options))?
        .extract()
}
#[pyfunction]
fn derive_storyboard_phase_a_completion_receipt_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    excluding(value, "receipt_digest")
}
#[pyfunction]
fn derive_storyboard_phase_a_completion_summary_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    excluding(value, "summary_digest")
}
#[pyfunction]
fn starreelsviewv1_assert_section_status_pair(obj: &Obj<'_>) -> PyResult<()> {
    let valid_pair = (obj.getattr("section")?.eq("LockGate")?
        && matches!(
            obj.getattr("status")?.extract::<String>()?.as_str(),
            "missing" | "awaiting_product_approval" | "revoked" | "digest_drift" | "ready"
        ))
        || (obj.getattr("section")?.eq("ScriptReview")?
            && obj.getattr("status")?.eq("awaiting_script_approval")?)
        || (obj.getattr("section")?.eq("PlanReview")?
            && obj.getattr("status")?.eq("awaiting_plan_approval")?)
        || (obj.getattr("section")?.eq("RunStatus")?
            && matches!(
                obj.getattr("status")?.extract::<String>()?.as_str(),
                "pending" | "rendering" | "ready" | "failed"
            ));
    if !(valid_pair) {
        return Err(PyValueError::new_err(
            "section does not match durable status",
        ));
    }
    Ok(())
}
#[pyfunction(signature=(obj, *, reviewing, product_review))]
fn starreelsviewv1_assert_review_shape(
    obj: &Obj<'_>,
    reviewing: bool,
    product_review: bool,
) -> PyResult<()> {
    if !(reviewing) && !(product_review) {
        if !obj.getattr("stage_output")?.is_none() || !obj.getattr("review_digest")?.is_none() {
            return Err(PyValueError::new_err(
                "non-review state cannot carry review-only fields",
            ));
        }
        return Ok(());
    }
    if obj.getattr("stage_output")?.is_none() || obj.getattr("review_digest")?.is_none() {
        return Err(PyValueError::new_err(
            "review state requires stage_output and review_digest",
        ));
    }
    if product_review {
        obj.call_method0("_assert_product_review_shape")?;
        return Ok(());
    }
    if !obj.getattr("provider_call")?.eq("confirmed")? || !obj.getattr("error")?.is_none() {
        return Err(PyValueError::new_err(
            "review state requires one confirmed script call",
        ));
    }
    Ok(())
}
#[pyfunction]
fn starreelsviewv1_assert_product_review_shape(obj: &Obj<'_>) -> PyResult<()> {
    if !(obj
        .getattr("stage_output")?
        .is_instance(&obj.py().import(MOD)?.getattr("ProductElementLockDraftV1")?)?)
    {
        return Err(PyValueError::new_err(
            "product review requires typed product draft",
        ));
    }
    if !obj
        .getattr("review_digest")?
        .eq(&obj.py().import(MOD)?.call_method1(
            "derive_star_product_lock_review_digest_v1",
            (&obj.getattr("stage_output")?,),
        )?)?
    {
        return Err(PyValueError::new_err(
            "product review digest does not bind the draft",
        ));
    }
    if !obj.getattr("provider_call")?.eq("none")? || !obj.getattr("error")?.is_none() {
        return Err(PyValueError::new_err(
            "product review cannot carry provider work or error",
        ));
    }
    Ok(())
}
#[pyfunction(signature=(obj, *, lock_gate))]
fn starreelsviewv1_assert_error_and_factory_shape(obj: &Obj<'_>, lock_gate: bool) -> PyResult<()> {
    let factory = obj.getattr("receipts")?.getattr("factory")?;
    if lock_gate {
        if !obj.getattr("provider_call")?.eq("none")? || !factory.is_none() {
            return Err(PyValueError::new_err("LockGate cannot carry provider work"));
        }
        let lock_has_no_error = matches!(
            obj.getattr("status")?.extract::<String>()?.as_str(),
            "ready" | "awaiting_product_approval"
        );
        if lock_has_no_error != obj.getattr("error")?.is_none() {
            return Err(PyValueError::new_err(
                "LockGate error does not match lock state",
            ));
        }
        return Ok(());
    }
    if obj.getattr("status")?.eq("failed")? {
        if obj.getattr("error")?.is_none()
            || !(factory.is_instance(
                &obj.py()
                    .import(MOD)?
                    .getattr("ReelsFactoryFailureReceiptV1")?,
            )? || factory.is_instance(
                &obj.py()
                    .import(MOD)?
                    .getattr("ReelsFactoryFailureReceiptV2")?,
            )?)
        {
            return Err(PyValueError::new_err(
                "failed state requires error and failure receipt",
            ));
        }
    } else {
        if !obj.getattr("error")?.is_none() {
            return Err(PyValueError::new_err(
                "non-failed state cannot carry an error",
            ));
        }
    }
    Ok(())
}
#[pyfunction(signature=(obj, *, reviewing, product_review))]
fn starreelsviewv1_assert_run_receipt_shape(
    obj: &Obj<'_>,
    reviewing: bool,
    product_review: bool,
) -> PyResult<()> {
    let factory = obj.getattr("receipts")?.getattr("factory")?;
    if (matches!(
        obj.getattr("status")?.extract::<String>()?.as_str(),
        "pending" | "rendering"
    ) && !(factory.is_instance(
        &obj.py()
            .import(MOD)?
            .getattr("ReelsFactoryProgressReceiptV1")?,
    )? || factory.is_instance(
        &obj.py()
            .import(MOD)?
            .getattr("ReelsFactoryProgressReceiptV2")?,
    )?)) {
        return Err(PyValueError::new_err(
            "active state requires progress receipt",
        ));
    }
    if obj.getattr("section")?.eq("RunStatus")?
        && obj.getattr("status")?.eq("ready")?
        && !(factory.is_instance(
            &obj.py()
                .import(MOD)?
                .getattr("_ReelsFactoryReadyReceiptV1")?,
        )? || factory.is_instance(&obj.py().import(MOD)?.getattr("ReelsFactoryReceiptV2")?)?)
    {
        return Err(PyValueError::new_err(
            "ready state requires final factory receipt",
        ));
    }
    if (reviewing || product_review) && !factory.is_none() {
        return Err(PyValueError::new_err(
            "review state cannot carry factory receipt",
        ));
    }
    Ok(())
}
#[pyfunction]
fn storyboardphaseacompletionreceiptv1_assert_completion_authority_scope(
    obj: &Obj<'_>,
) -> PyResult<()> {
    let approval = obj.getattr("paid_budget_approval_receipt")?;
    let authority = obj.getattr("paid_budget_authority")?;
    let script_revision = obj.getattr("ares_script_revision")?;
    let plan_revision = obj.getattr("ares_beat_plan_revision")?;
    if !(approval
        .call_method1("structurally_binds", (&authority,))?
        .is_truthy()?)
        || !authority.getattr("purpose")?.eq(&obj.getattr("purpose")?)?
        || !authority
            .getattr("workspace_id")?
            .eq(&obj.getattr("workspace_id")?)?
        || !authority.getattr("run_id")?.eq(&obj.getattr("run_id")?)?
        || !authority
            .getattr("factory_revision")?
            .eq(&obj.getattr("factory_revision")?)?
        || !authority
            .getattr("authority_digest")?
            .eq(&obj.getattr("paid_budget_authority_digest")?)?
        || !obj
            .py()
            .import("builtins")?
            .call_method1("tuple", (&authority.getattr("image_source_beat_indices")?,))?
            .eq(&obj.getattr("paid_source_beat_indices")?)?
        || !obj
            .getattr("ares_beat_plan_revision_digest")?
            .eq(&obj.getattr("plan_digest")?)?
        || !script_revision
            .getattr("revision_digest")?
            .eq(&obj.getattr("ares_script_revision_digest")?)?
        || !plan_revision
            .getattr("revision_digest")?
            .eq(&obj.getattr("plan_digest")?)?
        || !(plan_revision
            .call_method1("binds_script_revision", (&script_revision,))?
            .is_truthy()?)
        || !script_revision
            .getattr("workspace_id")?
            .eq(&obj.getattr("workspace_id")?)?
        || !script_revision
            .getattr("run_id")?
            .eq(&obj.getattr("run_id")?)?
        || !script_revision
            .getattr("factory_revision")?
            .eq(&obj.getattr("factory_revision")?)?
        || !obj
            .py()
            .import("builtins")?
            .call_method1(
                "len",
                (&plan_revision.getattr("beat_plan")?.getattr("beats")?,),
            )?
            .eq(16)?
    {
        return Err(PyValueError::new_err(
            "Phase-A paid authority does not bind completion scope",
        ));
    }
    Ok(())
}
#[pyfunction]
fn storyboardphaseacompletionreceiptv1_assert_purpose_lineage(obj: &Obj<'_>) -> PyResult<()> {
    let authority = obj.getattr("paid_budget_authority")?;
    let draft = obj.getattr("output_storyboard_draft")?;
    if obj.getattr("purpose")?.eq("storyboard_draft")? {
        if !authority.getattr("plan_digest")?.is_none()
            || !obj.getattr("input_storyboard_draft")?.is_none()
            || !obj.getattr("input_image_set_receipt")?.is_none()
            || !obj.getattr("paid_source_beat_indices")?.eq(&obj
                .py()
                .import("builtins")?
                .call_method1(
                    "tuple",
                    (&obj.py().import("builtins")?.call_method1("range", (&16,))?,),
                )?)?
            || !draft.getattr("revision")?.eq(1)?
            || !draft.getattr("parent_draft_digest")?.is_none()
        {
            return Err(PyValueError::new_err(
                "storyboard_draft completion requires initial output",
            ));
        }
        return Ok(());
    }
    let previous = obj.getattr("input_storyboard_draft")?;
    let previous_image_set = obj.getattr("input_image_set_receipt")?;
    if previous.is_none()
        || previous_image_set.is_none()
        || !(previous
            .call_method1("binds_image_set", (&previous_image_set,))?
            .is_truthy()?)
        || !authority
            .getattr("plan_digest")?
            .eq(&obj.getattr("plan_digest")?)?
        || !authority
            .getattr("storyboard_draft_digest")?
            .eq(&previous.getattr("draft_digest")?)?
        || !(draft
            .call_method(
                "is_valid_successor_of",
                (&previous,),
                Some(&{
                    let opt = PyDict::new(obj.py());
                    opt.set_item(
                        "replacement_image_set",
                        &obj.getattr("output_image_set_receipt")?,
                    )?;
                    opt
                }),
            )?
            .is_truthy()?)
    {
        return Err(PyValueError::new_err(
            "storyboard_regen input does not bind valid successor",
        ));
    }
    obj.call_method1("_assert_regen_cards_unchanged", (&previous, &draft))?;
    Ok(())
}
#[pyfunction]
fn storyboardphaseacompletionreceiptv1_assert_completion_terminal(obj: &Obj<'_>) -> PyResult<()> {
    if obj
        .py()
        .import(MOD)?
        .call_method1("_parse_utc", (&obj.getattr("completed_at_utc")?,))?
        .lt(&obj.py().import(MOD)?.call_method1(
            "_parse_utc",
            (&obj
                .getattr("output_image_set_receipt")?
                .getattr("completed_at_utc")?,),
        )?)?
    {
        return Err(PyValueError::new_err(
            "completed_at_utc precedes output image set completion",
        ));
    }
    if !obj
        .getattr("receipt_digest")?
        .eq(&obj.py().import(MOD)?.call_method1(
            "derive_storyboard_phase_a_completion_receipt_digest_v1",
            (&obj,),
        )?)?
    {
        return Err(PyValueError::new_err(
            "receipt_digest does not match Phase-A completion",
        ));
    }
    Ok(())
}
#[pyfunction]
fn starreelsviewv3_require_valid_section_status_pair(obj: &Obj<'_>) -> PyResult<()> {
    let valid_pair = (obj.getattr("section")?.eq("LockGate")?
        && matches!(
            obj.getattr("status")?.extract::<String>()?.as_str(),
            "missing" | "awaiting_product_approval" | "revoked" | "digest_drift" | "ready"
        ))
        || (obj.getattr("section")?.eq("ScriptReview")?
            && obj.getattr("status")?.eq("awaiting_script_approval")?)
        || (obj.getattr("section")?.eq("PlanReview")?
            && obj.getattr("status")?.eq("awaiting_plan_approval")?)
        || (obj.getattr("section")?.eq("StoryboardReview")?
            && matches!(
                obj.getattr("status")?.extract::<String>()?.as_str(),
                "storyboard_generating" | "awaiting_storyboard_review"
            ))
        || (obj.getattr("section")?.eq("ProductionBudgetApproval")?
            && obj
                .getattr("status")?
                .eq("awaiting_production_budget_approval")?)
        || (obj.getattr("section")?.eq("RunStatus")?
            && matches!(
                obj.getattr("status")?.extract::<String>()?.as_str(),
                "pending" | "rendering" | "ready" | "failed"
            ));
    if !(valid_pair) {
        return Err(PyValueError::new_err(
            "section does not match durable status",
        ));
    }
    Ok(())
}
#[pyfunction]
fn starreelsviewv3_bind_legacy_gate(obj: &Obj<'_>) -> PyResult<()> {
    if !obj
        .getattr("budget")?
        .getattr("purpose")?
        .eq("storyboard_draft")?
    {
        return Err(PyValueError::new_err(
            "legacy pre-storyboard gate requires draft budget purpose",
        ));
    }
    if !obj.getattr("storyboard")?.is_none() {
        return Err(PyValueError::new_err(
            "pre-storyboard gate cannot carry storyboard pointer",
        ));
    }
    if obj.getattr("section")?.eq("LockGate")? {
        obj.call_method0("_bind_lock_gate")?;
        return Ok(());
    }
    if obj.getattr("stage_output")?.is_none() || obj.getattr("review_digest")?.is_none() {
        return Err(PyValueError::new_err(
            "review state requires stage_output and review_digest",
        ));
    }
    if !obj.getattr("provider_call")?.eq("confirmed")? || !obj.getattr("error")?.is_none() {
        return Err(PyValueError::new_err(
            "review state requires one confirmed script call",
        ));
    }
    if !(obj.getattr("receipts")?.getattr("factory")?.is_instance(
        &obj.py()
            .import(MOD)?
            .getattr("ReelsFactoryProgressReceiptV3")?,
    )?) {
        return Err(PyValueError::new_err(
            "review state requires V3 progress receipt",
        ));
    }
    Ok(())
}
#[pyfunction]
fn starreelsviewv3_bind_lock_gate(obj: &Obj<'_>) -> PyResult<()> {
    let product_review = obj.getattr("status")?.eq("awaiting_product_approval")?;
    if product_review {
        if !(obj
            .getattr("stage_output")?
            .is_instance(&obj.py().import(MOD)?.getattr("ProductElementLockDraftV1")?)?)
        {
            return Err(PyValueError::new_err(
                "product review requires typed product draft",
            ));
        }
        if !obj
            .getattr("review_digest")?
            .eq(&obj.py().import(MOD)?.call_method1(
                "derive_star_product_lock_review_digest_v1",
                (&obj.getattr("stage_output")?,),
            )?)?
        {
            return Err(PyValueError::new_err(
                "product review digest does not bind the draft",
            ));
        }
    } else {
        if !obj.getattr("stage_output")?.is_none() || !obj.getattr("review_digest")?.is_none() {
            return Err(PyValueError::new_err(
                "non-review state cannot carry review-only fields",
            ));
        }
    }
    if !obj.getattr("provider_call")?.eq("none")?
        || !obj.getattr("receipts")?.getattr("factory")?.is_none()
    {
        return Err(PyValueError::new_err("LockGate cannot carry provider work"));
    }
    let lock_has_no_error = matches!(
        obj.getattr("status")?.extract::<String>()?.as_str(),
        "ready" | "awaiting_product_approval"
    );
    if lock_has_no_error != obj.getattr("error")?.is_none() {
        return Err(PyValueError::new_err(
            "LockGate error does not match lock state",
        ));
    }
    Ok(())
}
#[pyfunction]
fn starreelsviewv3_bind_storyboard_review(obj: &Obj<'_>) -> PyResult<()> {
    if !matches!(
        obj.getattr("budget")?
            .getattr("purpose")?
            .extract::<String>()?
            .as_str(),
        "storyboard_draft" | "storyboard_regen"
    ) {
        return Err(PyValueError::new_err(
            "StoryboardReview budget purpose is invalid",
        ));
    }
    if !obj.getattr("provider_call")?.eq("confirmed")?
        || !obj.getattr("error")?.is_none()
        || !(obj.getattr("receipts")?.getattr("factory")?.is_instance(
            &obj.py()
                .import(MOD)?
                .getattr("ReelsFactoryProgressReceiptV3")?,
        )?)
    {
        return Err(PyValueError::new_err(
            "StoryboardReview requires confirmed image work",
        ));
    }
    let pointer = obj.getattr("storyboard")?;
    if obj.getattr("status")?.eq("storyboard_generating")? {
        obj.call_method1("_bind_storyboard_generating", (&pointer,))?;
        return Ok(());
    }
    obj.call_method1("_bind_storyboard_ready_for_review", (&pointer,))?;
    Ok(())
}
#[pyfunction]
fn starreelsviewv3_bind_storyboard_generating(obj: &Obj<'_>, pointer: &Obj<'_>) -> PyResult<()> {
    if obj
        .getattr("budget")?
        .getattr("purpose")?
        .eq("storyboard_draft")?
    {
        if !pointer.is_none()
            || !obj.getattr("stage_output")?.is_none()
            || !obj.getattr("review_digest")?.is_none()
        {
            return Err(PyValueError::new_err(
                "storyboard draft generating cannot carry a projection",
            ));
        }
        return Ok(());
    }
    if pointer.is_none() {
        return Err(PyValueError::new_err(
            "storyboard regen generating requires a pointer",
        ));
    }
    if !pointer.getattr("approval_receipt_digest")?.is_none()
        || !pointer.getattr("execution_manifest_digest")?.is_none()
    {
        return Err(PyValueError::new_err(
            "generating storyboard cannot carry approval or execution manifest",
        ));
    }
    if !obj.getattr("stage_output")?.eq(pointer)? || !obj.getattr("review_digest")?.is_none() {
        return Err(PyValueError::new_err(
            "regen generating pointer must be echoed without review digest",
        ));
    }
    Ok(())
}
#[pyfunction]
fn starreelsviewv3_bind_storyboard_ready_for_review(
    obj: &Obj<'_>,
    pointer: &Obj<'_>,
) -> PyResult<()> {
    if pointer.is_none() || !obj.getattr("stage_output")?.eq(pointer)? {
        return Err(PyValueError::new_err(
            "storyboard review requires the current storyboard pointer",
        ));
    }
    if !pointer.getattr("approval_receipt_digest")?.is_none() {
        return Err(PyValueError::new_err(
            "unapproved storyboard review cannot carry approval",
        ));
    }
    if !pointer.getattr("execution_manifest_digest")?.is_none() {
        return Err(PyValueError::new_err(
            "storyboard review cannot carry execution manifest",
        ));
    }
    if !obj
        .getattr("review_digest")?
        .eq(&pointer.getattr("storyboard_digest")?)?
    {
        return Err(PyValueError::new_err(
            "review_digest does not bind current storyboard",
        ));
    }
    Ok(())
}
#[pyfunction]
fn starreelsviewv3_bind_production_budget_gate(obj: &Obj<'_>) -> PyResult<()> {
    if !obj
        .getattr("budget")?
        .getattr("purpose")?
        .eq("final_production")?
    {
        return Err(PyValueError::new_err(
            "ProductionBudgetApproval budget purpose is invalid",
        ));
    }
    let pointer = obj.getattr("storyboard")?;
    if pointer.is_none() || !obj.getattr("stage_output")?.eq(&pointer)? {
        return Err(PyValueError::new_err(
            "production budget gate requires storyboard pointer",
        ));
    }
    if pointer.getattr("approval_receipt_digest")?.is_none() {
        return Err(PyValueError::new_err(
            "production budget gate requires storyboard approval",
        ));
    }
    if !pointer.getattr("execution_manifest_digest")?.is_none() {
        return Err(PyValueError::new_err(
            "production budget gate cannot carry execution manifest",
        ));
    }
    if !obj
        .getattr("review_digest")?
        .eq(&pointer.getattr("approval_receipt_digest")?)?
    {
        return Err(PyValueError::new_err(
            "review_digest does not bind storyboard approval",
        ));
    }
    if !obj
        .getattr("budget")?
        .getattr("paid_budget_authority_digest")?
        .is_none()
    {
        return Err(PyValueError::new_err(
            "unapproved final budget cannot carry authority digest",
        ));
    }
    if !obj.getattr("provider_call")?.eq("none")?
        || !obj.getattr("error")?.is_none()
        || !obj.getattr("receipts")?.getattr("factory")?.is_none()
    {
        return Err(PyValueError::new_err(
            "production budget gate cannot carry provider work",
        ));
    }
    Ok(())
}
#[pyfunction]
fn starreelsviewv3_bind_two_stage_run(obj: &Obj<'_>) -> PyResult<()> {
    if !obj
        .getattr("budget")?
        .getattr("purpose")?
        .eq("final_production")?
    {
        return Err(PyValueError::new_err(
            "RunStatus budget purpose must be final_production",
        ));
    }
    if obj
        .getattr("budget")?
        .getattr("paid_budget_authority_digest")?
        .is_none()
    {
        return Err(PyValueError::new_err(
            "RunStatus requires final paid authority digest",
        ));
    }
    let pointer = obj.getattr("storyboard")?;
    obj.call_method1("_bind_two_stage_pointer", (&pointer,))?;
    obj.call_method0("_bind_two_stage_error")?;
    obj.call_method0("_bind_two_stage_factory")?;
    Ok(())
}
#[pyfunction]
fn starreelsviewv3_bind_two_stage_pointer(obj: &Obj<'_>, pointer: &Obj<'_>) -> PyResult<()> {
    if pointer.is_none()
        || pointer.getattr("approval_receipt_digest")?.is_none()
        || pointer.getattr("execution_manifest_digest")?.is_none()
    {
        return Err(PyValueError::new_err(
            "RunStatus requires approved execution manifest pointer",
        ));
    }
    if !obj.getattr("stage_output")?.is_none() || !obj.getattr("review_digest")?.is_none() {
        return Err(PyValueError::new_err(
            "RunStatus cannot carry review-only fields",
        ));
    }
    Ok(())
}
#[pyfunction]
fn starreelsviewv3_bind_two_stage_error(obj: &Obj<'_>) -> PyResult<()> {
    if obj.getattr("status")?.eq("failed")? {
        if obj.getattr("error")?.is_none()
            || !(obj.getattr("receipts")?.getattr("factory")?.is_instance(
                &obj.py()
                    .import(MOD)?
                    .getattr("ReelsFactoryFailureReceiptV3")?,
            )?)
        {
            return Err(PyValueError::new_err(
                "failed state requires error and failure receipt",
            ));
        }
    } else {
        if !obj.getattr("error")?.is_none() {
            return Err(PyValueError::new_err(
                "non-failed state cannot carry an error",
            ));
        }
    }
    Ok(())
}
#[pyfunction]
fn starreelsviewv3_bind_two_stage_factory(obj: &Obj<'_>) -> PyResult<()> {
    if (matches!(
        obj.getattr("status")?.extract::<String>()?.as_str(),
        "pending" | "rendering"
    ) && !(obj.getattr("receipts")?.getattr("factory")?.is_instance(
        &obj.py()
            .import(MOD)?
            .getattr("ReelsFactoryProgressReceiptV3")?,
    )?)) {
        return Err(PyValueError::new_err(
            "active state requires progress receipt",
        ));
    }
    if obj.getattr("status")?.eq("ready")?
        && !(obj.getattr("receipts")?.getattr("factory")?.is_instance(
            &obj.py()
                .import(MOD)?
                .getattr("ReelsFactoryCompletionSummaryV3")?,
        )?)
    {
        return Err(PyValueError::new_err(
            "ready state requires final factory summary",
        ));
    }
    Ok(())
}
#[pyfunction]
fn starreelsviewv3_bind_paid_budget_evidence(obj: &Obj<'_>) -> PyResult<()> {
    let approval = obj
        .getattr("receipts")?
        .getattr("paid_budget_approval_receipt")?;
    let authority = obj.getattr("receipts")?.getattr("paid_budget_authority")?;
    if obj.getattr("section")?.eq("ProductionBudgetApproval")? {
        obj.call_method1("_bind_unapproved_budget_evidence", (&approval, &authority))?;
        return Ok(());
    }
    if approval.is_none() || authority.is_none() {
        return Err(PyValueError::new_err(
            "V3 purpose state requires a complete paid budget pair",
        ));
    }
    obj.call_method1("_bind_paid_authority_budget", (&approval, &authority))?;
    let pointer = obj.getattr("storyboard")?;
    obj.call_method1("_bind_paid_authority_storyboard", (&authority, &pointer))?;
    obj.call_method1("_bind_paid_factory", (&authority, &pointer))?;
    Ok(())
}
#[pyfunction]
fn starreelsviewv3_bind_unapproved_budget_evidence(
    obj: &Obj<'_>,
    approval: &Obj<'_>,
    authority: &Obj<'_>,
) -> PyResult<()> {
    if !approval.is_none()
        || !authority.is_none()
        || !obj
            .getattr("budget")?
            .getattr("paid_budget_authority_digest")?
            .is_none()
    {
        return Err(PyValueError::new_err(
            "unapproved final budget cannot carry paid budget pair or authority",
        ));
    }
    Ok(())
}
#[pyfunction]
fn starreelsviewv3_bind_paid_authority_budget(
    obj: &Obj<'_>,
    approval: &Obj<'_>,
    authority: &Obj<'_>,
) -> PyResult<()> {
    if !(approval
        .call_method1("structurally_binds", (&authority,))?
        .is_truthy()?)
    {
        return Err(PyValueError::new_err(
            "paid budget pair does not structurally bind authority",
        ));
    }
    if !authority
        .getattr("purpose")?
        .eq(&obj.getattr("budget")?.getattr("purpose")?)?
    {
        return Err(PyValueError::new_err(
            "paid authority purpose does not match view budget purpose",
        ));
    }
    let observed_calls = {
        let data = PyDict::new(obj.py());
        data.set_item("script", &obj.getattr("budget")?.getattr("script")?)?;
        data.set_item("image", &obj.getattr("budget")?.getattr("image")?)?;
        data.set_item("video", &obj.getattr("budget")?.getattr("video")?)?;
        data.set_item("voice", &obj.getattr("budget")?.getattr("voice")?)?;
        data.set_item("render", &obj.getattr("budget")?.getattr("render")?)?;
        data.set_item("retries", &obj.getattr("budget")?.getattr("retries")?)?;
        data.set_item("fallbacks", &obj.getattr("budget")?.getattr("fallbacks")?)?;
        data.set_item(
            "character_lock",
            &obj.getattr("budget")?.getattr("character_lock")?,
        )?;
        data.into_any()
    };
    if !authority
        .getattr("paid_calls")?
        .call_method(
            "model_dump",
            (),
            Some(&{
                let opt = PyDict::new(obj.py());
                opt.set_item("mode", "python")?;
                opt
            }),
        )?
        .eq(&observed_calls)?
    {
        return Err(PyValueError::new_err(
            "paid authority calls do not match view budget",
        ));
    }
    if !authority
        .getattr("all_beat_count")?
        .eq(&obj.getattr("budget")?.getattr("all_beat_count")?)?
        || !authority
            .getattr("storyboard_scene_count")?
            .eq(&obj.getattr("budget")?.getattr("storyboard_scene_count")?)?
        || !authority.getattr("authority_digest")?.eq(&obj
            .getattr("budget")?
            .getattr("paid_budget_authority_digest")?)?
    {
        return Err(PyValueError::new_err(
            "paid authority does not bind the current view budget",
        ));
    }
    Ok(())
}
#[pyfunction]
fn starreelsviewv3_bind_paid_authority_storyboard(
    obj: &Obj<'_>,
    authority: &Obj<'_>,
    pointer: &Obj<'_>,
) -> PyResult<()> {
    if authority.getattr("purpose")?.eq("storyboard_regen")? {
        if pointer.is_none() {
            return Err(PyValueError::new_err(
                "regen authority requires current storyboard",
            ));
        }
        if obj.getattr("status")?.eq("storyboard_generating")?
            && !authority
                .getattr("storyboard_draft_digest")?
                .eq(&pointer.getattr("storyboard_digest")?)?
        {
            return Err(PyValueError::new_err(
                "regen authority does not bind current storyboard",
            ));
        }
    }
    if authority.getattr("purpose")?.eq("final_production")?
        && (pointer.is_none()
            || !authority
                .getattr("storyboard_draft_digest")?
                .eq(&pointer.getattr("storyboard_digest")?)?
            || !authority
                .getattr("storyboard_approval_receipt_digest")?
                .eq(&pointer.getattr("approval_receipt_digest")?)?)
    {
        return Err(PyValueError::new_err(
            "final authority does not bind approved storyboard",
        ));
    }
    Ok(())
}
#[pyfunction]
fn starreelsviewv3_bind_phase_a_completion_summary(obj: &Obj<'_>) -> PyResult<()> {
    let summary = obj
        .getattr("receipts")?
        .getattr("storyboard_phase_a_completion_summary")?;
    if obj
        .call_method0("_is_pre_phase_a_completion")?
        .is_truthy()?
    {
        if !summary.is_none() {
            return Err(PyValueError::new_err(
                "pre-completion state cannot carry Phase-A completion summary",
            ));
        }
        return Ok(());
    }
    if summary.is_none() {
        return Err(PyValueError::new_err(
            "post-Phase-A state requires Phase-A completion summary",
        ));
    }
    let pointer = obj.getattr("storyboard")?;
    if pointer.is_none() {
        return Err(PyValueError::new_err(
            "Phase-A completion summary requires storyboard pointer",
        ));
    }
    obj.call_method1("_bind_phase_a_summary_lineage", (&summary, &pointer))?;
    if obj.getattr("section")?.eq("StoryboardReview")? {
        obj.call_method1("_bind_phase_a_review_authority", (&summary, &pointer))?;
    }
    Ok(())
}
fn attr_eq(a: &Obj<'_>, ak: &str, b: &Obj<'_>, bk: &str) -> PyResult<bool> {
    a.getattr(ak)?.eq(b.getattr(bk)?)
}
fn by_source<'p>(rows: &Obj<'p>, receipt: bool) -> PyResult<Bound<'p, PyDict>> {
    let map = PyDict::new(rows.py());
    for row in rows.try_iter()? {
        let row = row?;
        let source = if receipt {
            row.getattr("request")?
        } else {
            row.clone()
        };
        map.set_item(source.getattr("source_beat_index")?, row)?;
    }
    Ok(map)
}
fn dump_json<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(v.py());
    kw.set_item("mode", "json")?;
    v.call_method("model_dump", (), Some(&kw))
}
#[pyfunction]
fn regen_cards(obj: &Obj<'_>, previous: &Obj<'_>, current: &Obj<'_>) -> PyResult<()> {
    let previous = by_source(&previous.getattr("cards")?, false)?.into_any();
    let current = by_source(&current.getattr("cards")?, false)?.into_any();
    let paid = obj.getattr("paid_source_beat_indices")?;
    for i in 0..16 {
        let a = previous.get_item(i)?;
        let b = current.get_item(i)?;
        let old = dump_json(&a)?;
        let new = dump_json(&b)?;
        for d in [&old, &new] {
            d.call_method1("pop", ("card_digest",))?;
            if paid.contains(i)? {
                d.call_method1("pop", ("selected_artifact",))?;
            }
        }
        check(
            old.eq(&new)? && (paid.contains(i)? || same(&a, &b, &["selected_artifact"])?),
            "regen changed an unpaid storyboard card",
        )?;
    }
    Ok(())
}
#[pyfunction]
fn output_evidence(obj: &Obj<'_>) -> PyResult<()> {
    let image = obj.getattr("output_image_set_receipt")?;
    let draft = obj.getattr("output_storyboard_draft")?;
    let script = obj
        .getattr("ares_script_revision")?
        .getattr("script_package")?;
    let plan = obj
        .getattr("ares_beat_plan_revision")?
        .getattr("beat_plan")?;
    check(
        same(
            &image,
            obj,
            &[
                "workspace_id",
                "run_id",
                "factory_revision",
                "plan_digest",
                "paid_source_beat_indices",
            ],
        )? && attr_eq(
            &image,
            "paid_budget_authority_digest",
            &obj.getattr("paid_budget_authority")?,
            "authority_digest",
        )? && draft
            .call_method1("binds_image_set", (&image,))?
            .is_truthy()?,
        "Phase-A output image set does not bind output draft",
    )?;
    for r in image.getattr("provider_receipts")?.try_iter()? {
        let req = r?.getattr("request")?;
        check(
            same(&req, obj, &["ares_script_revision_digest"])?
                && attr_eq(&req, "ares_beat_plan_revision_digest", obj, "plan_digest")?,
            "Phase-A image request revision evidence drifted",
        )?;
    }
    let cards = by_source(&draft.getattr("cards")?, false)?.into_any();
    for (i, b) in plan.getattr("beats")?.try_iter()?.enumerate() {
        let b = b?;
        let c = cards.get_item(i)?;
        check(
            attr_eq(&c, "voice_text", &b, "text")?
                && attr_eq(&c, "caption_text", &b, "caption")?
                && attr_eq(
                    &c,
                    "voice_text",
                    &script.getattr("voice_script")?.get_item(i)?,
                    "text",
                )?
                && attr_eq(
                    &c,
                    "caption_text",
                    &script.getattr("caption_script")?.get_item(i)?,
                    "text",
                )?,
            "storyboard card text does not match Ares revisions",
        )?;
    }
    Ok(())
}
#[pyfunction]
fn regen_images(obj: &Obj<'_>) -> PyResult<()> {
    if !obj.getattr("purpose")?.eq("storyboard_regen")? {
        return Ok(());
    }
    let prior = obj.getattr("input_storyboard_draft")?;
    let set = obj.getattr("input_image_set_receipt")?;
    check(
        !prior.is_none() && !set.is_none(),
        "storyboard_regen input does not bind valid successor",
    )?;
    let image = obj.getattr("output_image_set_receipt")?;
    check(
        attr_eq(
            &image,
            "previous_image_set_receipt_digest",
            &set,
            "receipt_digest",
        )?,
        "regen image set does not bind prior sealed image set",
    )?;
    let images = by_source(&image.getattr("images")?, false)?.into_any();
    let cards = by_source(&prior.getattr("cards")?, false)?.into_any();
    let before = by_source(&set.getattr("provider_receipts")?, true)?.into_any();
    let after = by_source(&image.getattr("provider_receipts")?, true)?.into_any();
    let paid = obj.getattr("paid_source_beat_indices")?;
    for i in 0..16 {
        if !paid.contains(i)? {
            check(
                same(
                    &cards.get_item(i)?.getattr("selected_artifact")?,
                    &images.get_item(i)?,
                    &["artifact_id", "artifact_digest"],
                )? && after.get_item(i)?.eq(before.get_item(i)?)?,
                "regen replaced an unpaid image artifact",
            )?;
        }
    }
    Ok(())
}
fn carrier<'p>(
    obj: &Obj<'p>,
    revision: &Obj<'p>,
    digest: &Obj<'p>,
    images: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let kw = PyDict::new(py);
    kw.set_item("contract_version", "FactoryStoryboardCarrier.v1")?;
    kw.set_item("storyboard_revision", revision)?;
    kw.set_item("storyboard_digest", digest)?;
    kw.set_item("image_set_receipt_digest", images)?;
    kw.set_item("approval_receipt_digest", py.None())?;
    kw.set_item("execution_manifest_digest", py.None())?;
    py.import(MOD)?
        .getattr("FactoryStoryboardCarrierV1")?
        .call((), Some(&kw))
}
#[pyfunction]
fn paid_receipts(obj: &Obj<'_>) -> PyResult<()> {
    let image = obj.getattr("output_image_set_receipt")?;
    let items = image.getattr("provider_receipts")?;
    let authority = obj.getattr("paid_budget_authority")?;
    let mut digests = Vec::new();
    let mut valid = true;
    for i in obj.getattr("paid_source_beat_indices")?.try_iter()? {
        let row = items.get_item(i?)?;
        digests.push(row.getattr("receipt_digest")?);
        let req = row.getattr("request")?;
        valid &= same(&req, obj, &["purpose"])?
            && attr_eq(
                &req,
                "paid_budget_authority_digest",
                &authority,
                "authority_digest",
            )?;
    }
    check(
        valid
            && obj
                .getattr("paid_image_provider_receipt_digests")?
                .eq(PyTuple::new(obj.py(), digests)?)?,
        "paid source receipts do not match Phase-A authority",
    )?;
    let draft = obj.getattr("output_storyboard_draft")?;
    check(
        obj.getattr("output_storyboard_carrier")?.eq(carrier(
            obj,
            &draft.getattr("revision")?,
            &draft.getattr("draft_digest")?,
            &image.getattr("receipt_digest")?,
        )?)?,
        "output storyboard carrier does not bind output storyboard",
    )
}
#[pyfunction]
fn summary_lineage(summary: &Obj<'_>, pointer: &Obj<'_>) -> PyResult<()> {
    check(
        attr_eq(
            summary,
            "output_image_set_receipt_digest",
            pointer,
            "image_set_receipt_digest",
        )? && !pointer
            .getattr("storyboard_revision")?
            .lt(summary.getattr("output_storyboard_revision")?)?,
        "Phase-A completion does not bind storyboard lineage",
    )?;
    check(
        !attr_eq(
            pointer,
            "storyboard_revision",
            summary,
            "output_storyboard_revision",
        )? || attr_eq(
            pointer,
            "storyboard_digest",
            summary,
            "output_storyboard_digest",
        )?,
        "Phase-A completion does not bind current storyboard",
    )
}
#[pyfunction]
fn review_authority(obj: &Obj<'_>, summary: &Obj<'_>, pointer: &Obj<'_>) -> PyResult<()> {
    let authority = obj.getattr("receipts")?.getattr("paid_budget_authority")?;
    check(
        same(summary, &obj.getattr("budget")?, &["purpose"])?
            && !authority.is_none()
            && attr_eq(
                summary,
                "paid_budget_authority_digest",
                &authority,
                "authority_digest",
            )?,
        "Phase-A completion does not bind image authority",
    )?;
    if attr_eq(
        pointer,
        "storyboard_revision",
        summary,
        "output_storyboard_revision",
    )? {
        let ptr = carrier(
            obj,
            &pointer.getattr("storyboard_revision")?,
            &pointer.getattr("storyboard_digest")?,
            &pointer.getattr("image_set_receipt_digest")?,
        )?;
        check(
            summary
                .getattr("output_storyboard_carrier_digest")?
                .eq(derive_factory_storyboard_carrier_digest_v1(&ptr)?)?,
            "Phase-A completion carrier digest drifted",
        )?;
    }
    Ok(())
}
#[pyfunction]
fn pre_completion(obj: &Obj<'_>) -> PyResult<bool> {
    Ok(matches!(
        obj.getattr("section")?.extract::<String>()?.as_str(),
        "LockGate" | "ScriptReview" | "PlanReview"
    ) || obj.getattr("status")?.eq("storyboard_generating")?)
}
#[pyfunction]
fn summary_digest<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(
        obj.getattr("summary_digest")?
            .eq(derive_storyboard_phase_a_completion_summary_digest_v1(obj)?)?,
        "summary_digest does not match Phase-A summary",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn bind_completion<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    for method in [
        "_assert_completion_authority_scope",
        "_assert_purpose_lineage",
        "_assert_output_evidence",
        "_assert_paid_receipts_and_carrier",
        "_assert_regen_image_preservation",
        "_assert_completion_terminal",
    ] {
        obj.call_method0(method)?;
    }
    Ok(obj.clone())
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
fn binds_paid_operations(
    obj: &Obj<'_>,
    authority: &Obj<'_>,
    operation_proofs: &Obj<'_>,
) -> PyResult<bool> {
    let kw = PyDict::new(obj.py());
    kw.set_item(
        "previous_image_set",
        obj.getattr("input_image_set_receipt")?,
    )?;
    obj.getattr("output_image_set_receipt")?
        .call_method(
            "binds_paid_operations",
            (authority, operation_proofs),
            Some(&kw),
        )?
        .extract()
}
fn versioned<'p>(value: &Obj<'p>, carrier: bool) -> PyResult<Obj<'p>> {
    if !value.is_instance_of::<PyDict>() {
        return Ok(value.clone());
    }
    let tag = value.call_method1("get", ("contract_version",))?;
    let class = if tag.eq("ProductElementLockDraft.v1")? {
        "ProductElementLockDraftV1"
    } else if carrier && tag.eq("FactoryStoryboardCarrier.v1")? {
        "FactoryStoryboardCarrierV1"
    } else {
        return Ok(value.clone());
    };
    value
        .py()
        .import(MOD)?
        .getattr(class)?
        .call_method1("model_validate", (value,))
}
#[pyfunction]
fn freeze_product<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    versioned(value, false)
}
#[pyfunction]
fn freeze_output<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    versioned(value, true)
}
fn is(obj: &Obj<'_>, names: &[&str]) -> PyResult<bool> {
    let m = obj.py().import(MOD)?;
    for n in names {
        if obj.is_instance(&m.getattr(*n)?)? {
            return Ok(true);
        }
    }
    Ok(false)
}
fn attempts(factory: &Obj<'_>) -> PyResult<&'static str> {
    let counts = factory
        .getattr("provider_attempts")?
        .call_method0("model_dump")?
        .call_method0("values")?;
    Ok(
        if factory
            .py()
            .import("builtins")?
            .call_method1("sum", (counts,))?
            .gt(0)?
        {
            "confirmed"
        } else {
            "none"
        },
    )
}
#[pyfunction]
fn factory_provider_call(factory: &Obj<'_>) -> PyResult<Option<String>> {
    if is(
        factory,
        &[
            "ReelsFactoryFailureReceiptV1",
            "ReelsFactoryFailureReceiptV2",
        ],
    )? {
        return factory.getattr("provider_call")?.extract();
    }
    if is(
        factory,
        &[
            "ReelsFactoryProgressReceiptV1",
            "ReelsFactoryProgressReceiptV2",
        ],
    )? {
        return Ok(Some(attempts(factory)?.into()));
    }
    if is(
        factory,
        &["_ReelsFactoryReadyReceiptV1", "ReelsFactoryReceiptV2"],
    )? {
        return Ok(Some("confirmed".into()));
    }
    Ok(None)
}
#[pyfunction]
fn bind_view<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.call_method0("_assert_section_status_pair")?;
    let section = obj.getattr("section")?.extract::<String>()?;
    let pair = PyDict::new(obj.py());
    pair.set_item(
        "reviewing",
        matches!(section.as_str(), "ScriptReview" | "PlanReview"),
    )?;
    pair.set_item(
        "product_review",
        section == "LockGate" && obj.getattr("status")?.eq("awaiting_product_approval")?,
    )?;
    obj.call_method("_assert_review_shape", (), Some(&pair))?;
    let lock = PyDict::new(obj.py());
    lock.set_item("lock_gate", section == "LockGate")?;
    obj.call_method("_assert_error_and_factory_shape", (), Some(&lock))?;
    obj.call_method("_assert_run_receipt_shape", (), Some(&pair))?;
    let expected = obj.call_method1(
        "_factory_provider_call",
        (obj.getattr("receipts")?.getattr("factory")?,),
    )?;
    check(
        expected.is_none() || obj.getattr("provider_call")?.eq(expected)?,
        "provider_call does not match typed factory receipt",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn bind_v2_budget<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let f = obj.getattr("receipts")?.getattr("factory")?;
    if is(&f, &["ReelsFactoryReceiptV2"])? {
        let budget = obj.getattr("budget")?;
        let receipt = budget.getattr("beat_artifact_set_receipt")?;
        check(
            !receipt.is_none()
                && same(&f, &budget, &["paid_budget_authority_digest"])?
                && attr_eq(
                    &f,
                    "beat_artifact_set_receipt_digest",
                    &receipt,
                    "receipt_digest",
                )?,
            "sealed all-beat budget does not match ready receipt",
        )?;
    }
    Ok(obj.clone())
}
#[pyfunction]
fn bind_v3_view<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.call_method0("_require_valid_section_status_pair")?;
    let section = obj.getattr("section")?.extract::<String>()?;
    let method = match section.as_str() {
        "LockGate" | "ScriptReview" | "PlanReview" => "_bind_legacy_gate",
        "StoryboardReview" => "_bind_storyboard_review",
        "ProductionBudgetApproval" => "_bind_production_budget_gate",
        _ => "_bind_two_stage_run",
    };
    for f in [
        method,
        "_bind_phase_a_completion_summary",
        "_bind_paid_budget_evidence",
        "_bind_factory_receipt_provider_state",
    ] {
        obj.call_method0(f)?;
    }
    Ok(obj.clone())
}
#[pyfunction]
fn v3_budget<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let m = obj.py().import(MOD)?;
    let purpose = obj.getattr("purpose")?;
    check(
        obj.getattr("purpose_label")?.eq(m
            .getattr("_STAR_REELS_PURPOSE_LABELS_V3")?
            .get_item(&purpose)?)?,
        "purpose_label does not match purpose",
    )?;
    let opts = PyDict::new(obj.py());
    opts.set_item(
        "storyboard_scene_count",
        obj.getattr("storyboard_scene_count")?,
    )?;
    opts.set_item(
        "regen_image_count",
        if purpose.eq("storyboard_regen")? {
            obj.getattr("image")?
        } else {
            obj.py().None().into_bound(obj.py())
        },
    )?;
    let expected = m.call_method("factory_paid_call_cardinality_v2", (&purpose,), Some(&opts))?;
    let observed = PyDict::new(obj.py());
    for k in [
        "script",
        "image",
        "video",
        "voice",
        "render",
        "retries",
        "fallbacks",
        "character_lock",
    ] {
        observed.set_item(k, obj.getattr(k)?)?;
    }
    check(
        observed.eq(expected)?,
        "paid call mask does not match purpose",
    )?;
    let scene = obj.getattr("storyboard_scene_video_set_summary")?;
    check(
        purpose.eq("final_production")? || scene.is_none(),
        "storyboard budget cannot carry scene video summary",
    )?;
    if !scene.is_none() {
        check(
            !obj.getattr("paid_budget_authority_digest")?.is_none()
                && same(&scene, obj, &["storyboard_scene_count"])?
                && attr_eq(
                    &scene,
                    "final_production_authority_digest",
                    obj,
                    "paid_budget_authority_digest",
                )?,
            "scene video summary does not match final paid budget",
        )?;
    }
    Ok(obj.clone())
}
#[pyfunction]
fn paid_factory(obj: &Obj<'_>, authority: &Obj<'_>, pointer: &Obj<'_>) -> PyResult<()> {
    let f = obj.getattr("receipts")?.getattr("factory")?;
    let final_purpose = authority.getattr("purpose")?.eq("final_production")?;
    if is(
        &f,
        &[
            "ReelsFactoryProgressReceiptV3",
            "ReelsFactoryFailureReceiptV3",
        ],
    )? {
        check(
            f.call_method1("structurally_binds", (authority,))?
                .is_truthy()?,
            "factory receipt does not bind paid authority",
        )?;
        check(
            same(&f, obj, &["revision"])?,
            "factory receipt revision does not match view",
        )?;
        let digest = if final_purpose && !pointer.is_none() {
            pointer.getattr("execution_manifest_digest")?
        } else {
            obj.py().None().into_bound(obj.py())
        };
        check(
            f.getattr("storyboard_execution_manifest_digest")?
                .eq(digest)?,
            "factory receipt execution manifest does not match storyboard",
        )?;
    } else if is(&f, &["ReelsFactoryCompletionSummaryV3"])? {
        check(
            final_purpose
                && !pointer.is_none()
                && same(
                    &f,
                    authority,
                    &["workspace_id", "run_id", "factory_revision", "plan_digest"],
                )?
                && attr_eq(
                    &f,
                    "paid_budget_authority_digest",
                    authority,
                    "authority_digest",
                )?
                && attr_eq(
                    &f,
                    "storyboard_execution_manifest_digest",
                    pointer,
                    "execution_manifest_digest",
                )?,
            "factory success does not bind final paid authority",
        )?;
    }
    Ok(())
}
#[pyfunction]
fn provider_state(obj: &Obj<'_>) -> PyResult<()> {
    let f = obj.getattr("receipts")?.getattr("factory")?;
    let expected = if is(&f, &["ReelsFactoryFailureReceiptV3"])? {
        f.getattr("provider_call")?.extract::<String>()?
    } else if is(&f, &["ReelsFactoryProgressReceiptV3"])? {
        attempts(&f)?.to_owned()
    } else if is(&f, &["ReelsFactoryCompletionSummaryV3"])? {
        let budget = obj.getattr("budget")?;
        let scene = budget.getattr("storyboard_scene_video_set_summary")?;
        let ptr = obj.getattr("storyboard")?;
        check(
            !scene.is_none()
                && !ptr.is_none()
                && attr_eq(
                    &f,
                    "storyboard_scene_video_set_receipt_digest",
                    &scene,
                    "scene_video_set_receipt_digest",
                )?
                && attr_eq(
                    &f,
                    "storyboard_scene_video_set_summary_digest",
                    &scene,
                    "summary_digest",
                )?
                && same(&f, &budget, &["paid_budget_authority_digest"])?
                && attr_eq(
                    &f,
                    "storyboard_execution_manifest_digest",
                    &ptr,
                    "execution_manifest_digest",
                )?,
            "sealed scene video budget does not match ready summary",
        )?;
        "confirmed".to_owned()
    } else {
        return Ok(());
    };
    check(
        obj.getattr("provider_call")?.eq(expected)?,
        "provider_call does not match typed factory receipt",
    )
}
#[pyfunction(signature=(cls,completion,*,authority,operation_proofs))]
fn from_completion<'p>(
    cls: &Obj<'p>,
    completion: &Obj<'p>,
    authority: &Obj<'p>,
    operation_proofs: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    check(
        completion
            .call_method1("binds_paid_operations", (authority, operation_proofs))?
            .is_truthy()?,
        "Phase-A summary requires verified live or historical operation proof",
    )?;
    let body = PyDict::new(cls.py());
    body.set_item("contract_version", "StoryboardPhaseACompletionSummary.v1")?;
    for k in [
        "workspace_id",
        "run_id",
        "factory_revision",
        "purpose",
        "plan_digest",
        "paid_budget_authority_digest",
        "completed_at_utc",
    ] {
        body.set_item(k, completion.getattr(k)?)?
    }
    let paid = completion.getattr("paid_budget_authority")?;
    for k in ["max_total_cost_microunits", "currency"] {
        body.set_item(k, paid.getattr(k)?)?;
    }
    let draft = completion.getattr("output_storyboard_draft")?;
    body.set_item("output_storyboard_revision", draft.getattr("revision")?)?;
    body.set_item("output_storyboard_digest", draft.getattr("draft_digest")?)?;
    body.set_item(
        "output_image_set_receipt_digest",
        completion
            .getattr("output_image_set_receipt")?
            .getattr("receipt_digest")?,
    )?;
    body.set_item(
        "output_storyboard_carrier_digest",
        derive_factory_storyboard_carrier_digest_v1(
            &completion.getattr("output_storyboard_carrier")?,
        )?,
    )?;
    body.set_item("image_count", 16)?;
    body.set_item(
        "completion_receipt_digest",
        completion.getattr("receipt_digest")?,
    )?;
    body.set_item(
        "summary_digest",
        derive_storyboard_phase_a_completion_summary_digest_v1(body.as_any())?,
    )?;
    cls.call_method1("model_validate", (body,))
}
#[pyfunction(signature=(obj,completion,*,authority,operation_proofs))]
fn summary_binds(
    obj: &Obj<'_>,
    completion: &Obj<'_>,
    authority: &Obj<'_>,
    operation_proofs: &Obj<'_>,
) -> PyResult<bool> {
    let kw = PyDict::new(obj.py());
    kw.set_item("authority", authority)?;
    kw.set_item("operation_proofs", operation_proofs)?;
    obj.eq(obj.call_method("from_completion", (completion,), Some(&kw))?)
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    imports(m, "typing", &["Any", "Literal"])?;
    imports(
        m,
        "pydantic",
        &[
            "BaseModel",
            "ConfigDict",
            "Field",
            "field_validator",
            "model_validator",
        ],
    )?;
    imports(
        m,
        "hiob_contracts.ares_script_revision_v1",
        &[
            "AresApprovalReceiptV1",
            "AresBeatPlanRevisionV1",
            "AresScriptRevisionV1",
            "DigestStr",
            "NonBlankStr",
            "NonNegativeInt",
            "UtcTimestamp",
            "UuidStr",
            "_parse_utc",
            "canonical_contract_digest_v1",
        ],
    )?;
    imports(
        m,
        "hiob_contracts.all_beat_video",
        &["BeatArtifactSetReceiptV1", "ReelsFactoryReceiptV2"],
    )?;
    imports(
        m,
        "hiob_contracts.artemis_product_lock_v1",
        &["ProductElementLockDraftV1"],
    )?;
    imports(
        m,
        "hiob_contracts.reels_factory_failure_v1",
        &[
            "ReelsFactoryFailureReceiptV1",
            "ReelsFactoryFailureReceiptV2",
        ],
    )?;
    imports(
        m,
        "hiob_contracts.reels_factory_progress_v1",
        &[
            "ReelsFactoryProgressReceiptV1",
            "ReelsFactoryProgressReceiptV2",
            "ReelsFactoryProviderAttemptsV1",
        ],
    )?;
    imports(
        m,
        "hiob_contracts.storyboard_two_stage_v1",
        &[
            "FactoryPaidBudgetApprovalReceiptV2",
            "FactoryPaidBudgetAuthorityV2",
            "FactoryPaidBudgetPurposeV2",
            "ReelsFactoryCompletionSummaryV3",
            "ReelsFactoryFailureReceiptV3",
            "ReelsFactoryProgressReceiptV3",
            "StoryboardDraftV1",
            "StoryboardImageSetReceiptV1",
            "StoryboardSceneVideoSetSummaryV1",
            "factory_paid_call_cardinality_v2",
        ],
    )?;
    m.add_function(wrap_pyfunction!(
        derive_star_product_lock_review_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_factory_storyboard_carrier_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_phase_a_completion_receipt_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_phase_a_completion_summary_digest_v1,
        m
    )?)?;
    m.add(
        "FACTORY_STORYBOARD_CARRIER_VERSION_V1",
        "FactoryStoryboardCarrier.v1",
    )?;
    let raw = include_str!("schema/star_reels_view_v1.json");
    let specs = schema(m, raw)?;
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "_StarReelsBudgetV1", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "_StarReelsBudgetMultiBeatV1",
            Some(("_bind_per_beat_lanes", wrap_pyfunction!(paired_lanes, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "_StarReelsBudgetV2",
            Some((
                "_bind_all_paid_beat_lanes",
                wrap_pyfunction!(paid_lanes, m)?,
            )),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "_AtroposRenderArtifactV1", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "_AtroposRenderReceiptV1",
            &validators,
            "_require_https_output",
            &["output_url"],
            FieldMethod::Validate("after"),
            wrap_pyfunction!(https, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "_AtroposRenderReceiptV1",
            Some(("_bind_render_digest", wrap_pyfunction!(render_seal, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "_ZeroProviderReplaysV1", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "_ReelsFactoryReadyReceiptV1",
            Some(("_bind_ready_success", wrap_pyfunction!(ready, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "_StarReelsViewReceiptsV1", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "_StarReelsViewReceiptsV2", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "StarReelsViewV1",
            &validators,
            "_freeze_product_review",
            &["stage_output"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(freeze_product, m)?,
        )?;
        let cls = model_with_validators(
            m,
            &specs,
            "StarReelsViewV1",
            Some(("_bind_view_shape_to_state", wrap_pyfunction!(bind_view, m)?)),
            &validators,
        )?;
        cls.setattr(
            "_assert_section_status_pair",
            instance_method(
                m,
                "StarReelsViewV1",
                "_assert_section_status_pair",
                wrap_pyfunction!(starreelsviewv1_assert_section_status_pair, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_assert_review_shape",
            instance_method(
                m,
                "StarReelsViewV1",
                "_assert_review_shape",
                wrap_pyfunction!(starreelsviewv1_assert_review_shape, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_assert_product_review_shape",
            instance_method(
                m,
                "StarReelsViewV1",
                "_assert_product_review_shape",
                wrap_pyfunction!(starreelsviewv1_assert_product_review_shape, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_assert_error_and_factory_shape",
            instance_method(
                m,
                "StarReelsViewV1",
                "_assert_error_and_factory_shape",
                wrap_pyfunction!(starreelsviewv1_assert_error_and_factory_shape, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_assert_run_receipt_shape",
            instance_method(
                m,
                "StarReelsViewV1",
                "_assert_run_receipt_shape",
                wrap_pyfunction!(starreelsviewv1_assert_run_receipt_shape, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_factory_provider_call",
            m.py().import("builtins")?.call_method1(
                "staticmethod",
                (instance_method(
                    m,
                    "StarReelsViewV1",
                    "_factory_provider_call",
                    wrap_pyfunction!(factory_provider_call, m)?.into_any(),
                )?,),
            )?,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "StarReelsViewV2",
            Some((
                "_bind_budget_to_ready_authority",
                wrap_pyfunction!(bind_v2_budget, m)?,
            )),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "FactoryStoryboardCarrierV1",
            Some((
                "_require_approval_before_execution",
                wrap_pyfunction!(carrier_gate, m)?,
            )),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "StoryboardPhaseACompletionReceiptV1",
            &validators,
            "_tuple_fields",
            &[
                "paid_source_beat_indices",
                "paid_image_provider_receipt_digests",
            ],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(tuple_fields, m)?,
        )?;
        let cls = model_with_validators(
            m,
            &specs,
            "StoryboardPhaseACompletionReceiptV1",
            Some(("_bind_completion", wrap_pyfunction!(bind_completion, m)?)),
            &validators,
        )?;
        cls.setattr(
            "_assert_completion_authority_scope",
            instance_method(
                m,
                "StoryboardPhaseACompletionReceiptV1",
                "_assert_completion_authority_scope",
                wrap_pyfunction!(
                    storyboardphaseacompletionreceiptv1_assert_completion_authority_scope,
                    m
                )?
                .into_any(),
            )?,
        )?;
        cls.setattr(
            "_assert_regen_cards_unchanged",
            instance_method(
                m,
                "StoryboardPhaseACompletionReceiptV1",
                "_assert_regen_cards_unchanged",
                wrap_pyfunction!(regen_cards, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_assert_purpose_lineage",
            instance_method(
                m,
                "StoryboardPhaseACompletionReceiptV1",
                "_assert_purpose_lineage",
                wrap_pyfunction!(
                    storyboardphaseacompletionreceiptv1_assert_purpose_lineage,
                    m
                )?
                .into_any(),
            )?,
        )?;
        cls.setattr(
            "_assert_output_evidence",
            instance_method(
                m,
                "StoryboardPhaseACompletionReceiptV1",
                "_assert_output_evidence",
                wrap_pyfunction!(output_evidence, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_assert_paid_receipts_and_carrier",
            instance_method(
                m,
                "StoryboardPhaseACompletionReceiptV1",
                "_assert_paid_receipts_and_carrier",
                wrap_pyfunction!(paid_receipts, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_assert_regen_image_preservation",
            instance_method(
                m,
                "StoryboardPhaseACompletionReceiptV1",
                "_assert_regen_image_preservation",
                wrap_pyfunction!(regen_images, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_assert_completion_terminal",
            instance_method(
                m,
                "StoryboardPhaseACompletionReceiptV1",
                "_assert_completion_terminal",
                wrap_pyfunction!(
                    storyboardphaseacompletionreceiptv1_assert_completion_terminal,
                    m
                )?
                .into_any(),
            )?,
        )?;
        cls.setattr(
            "binds_paid_operations",
            instance_method(
                m,
                "StoryboardPhaseACompletionReceiptV1",
                "binds_paid_operations",
                wrap_pyfunction!(binds_paid_operations, m)?.into_any(),
            )?,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        let cls = model_with_validators(
            m,
            &specs,
            "StoryboardPhaseACompletionSummaryV1",
            Some(("_bind_summary_digest", wrap_pyfunction!(summary_digest, m)?)),
            &validators,
        )?;
        cls.setattr(
            "from_completion",
            m.py().import("builtins")?.call_method1(
                "classmethod",
                (instance_method(
                    m,
                    "StoryboardPhaseACompletionSummaryV1",
                    "from_completion",
                    wrap_pyfunction!(from_completion, m)?.into_any(),
                )?,),
            )?,
        )?;
        cls.setattr(
            "binds",
            instance_method(
                m,
                "StoryboardPhaseACompletionSummaryV1",
                "binds",
                wrap_pyfunction!(summary_binds, m)?.into_any(),
            )?,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "_StarReelsViewReceiptsV3", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "StarReelsBudgetV3",
            Some((
                "_bind_purpose_label_and_paid_call_mask",
                wrap_pyfunction!(v3_budget, m)?,
            )),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "StarReelsViewV3",
            &validators,
            "_freeze_typed_review_output",
            &["stage_output"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(freeze_output, m)?,
        )?;
        let cls = model_with_validators(
            m,
            &specs,
            "StarReelsViewV3",
            Some((
                "_bind_view_shape_to_state",
                wrap_pyfunction!(bind_v3_view, m)?,
            )),
            &validators,
        )?;
        cls.setattr(
            "_require_valid_section_status_pair",
            instance_method(
                m,
                "StarReelsViewV3",
                "_require_valid_section_status_pair",
                wrap_pyfunction!(starreelsviewv3_require_valid_section_status_pair, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_bind_legacy_gate",
            instance_method(
                m,
                "StarReelsViewV3",
                "_bind_legacy_gate",
                wrap_pyfunction!(starreelsviewv3_bind_legacy_gate, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_bind_lock_gate",
            instance_method(
                m,
                "StarReelsViewV3",
                "_bind_lock_gate",
                wrap_pyfunction!(starreelsviewv3_bind_lock_gate, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_bind_storyboard_review",
            instance_method(
                m,
                "StarReelsViewV3",
                "_bind_storyboard_review",
                wrap_pyfunction!(starreelsviewv3_bind_storyboard_review, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_bind_storyboard_generating",
            instance_method(
                m,
                "StarReelsViewV3",
                "_bind_storyboard_generating",
                wrap_pyfunction!(starreelsviewv3_bind_storyboard_generating, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_bind_storyboard_ready_for_review",
            instance_method(
                m,
                "StarReelsViewV3",
                "_bind_storyboard_ready_for_review",
                wrap_pyfunction!(starreelsviewv3_bind_storyboard_ready_for_review, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_bind_production_budget_gate",
            instance_method(
                m,
                "StarReelsViewV3",
                "_bind_production_budget_gate",
                wrap_pyfunction!(starreelsviewv3_bind_production_budget_gate, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_bind_two_stage_run",
            instance_method(
                m,
                "StarReelsViewV3",
                "_bind_two_stage_run",
                wrap_pyfunction!(starreelsviewv3_bind_two_stage_run, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_bind_two_stage_pointer",
            instance_method(
                m,
                "StarReelsViewV3",
                "_bind_two_stage_pointer",
                wrap_pyfunction!(starreelsviewv3_bind_two_stage_pointer, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_bind_two_stage_error",
            instance_method(
                m,
                "StarReelsViewV3",
                "_bind_two_stage_error",
                wrap_pyfunction!(starreelsviewv3_bind_two_stage_error, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_bind_two_stage_factory",
            instance_method(
                m,
                "StarReelsViewV3",
                "_bind_two_stage_factory",
                wrap_pyfunction!(starreelsviewv3_bind_two_stage_factory, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_bind_paid_budget_evidence",
            instance_method(
                m,
                "StarReelsViewV3",
                "_bind_paid_budget_evidence",
                wrap_pyfunction!(starreelsviewv3_bind_paid_budget_evidence, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_bind_unapproved_budget_evidence",
            instance_method(
                m,
                "StarReelsViewV3",
                "_bind_unapproved_budget_evidence",
                wrap_pyfunction!(starreelsviewv3_bind_unapproved_budget_evidence, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_bind_paid_authority_budget",
            instance_method(
                m,
                "StarReelsViewV3",
                "_bind_paid_authority_budget",
                wrap_pyfunction!(starreelsviewv3_bind_paid_authority_budget, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_bind_paid_authority_storyboard",
            instance_method(
                m,
                "StarReelsViewV3",
                "_bind_paid_authority_storyboard",
                wrap_pyfunction!(starreelsviewv3_bind_paid_authority_storyboard, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_bind_paid_factory",
            instance_method(
                m,
                "StarReelsViewV3",
                "_bind_paid_factory",
                wrap_pyfunction!(paid_factory, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_bind_phase_a_completion_summary",
            instance_method(
                m,
                "StarReelsViewV3",
                "_bind_phase_a_completion_summary",
                wrap_pyfunction!(starreelsviewv3_bind_phase_a_completion_summary, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_is_pre_phase_a_completion",
            instance_method(
                m,
                "StarReelsViewV3",
                "_is_pre_phase_a_completion",
                wrap_pyfunction!(pre_completion, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_bind_phase_a_summary_lineage",
            m.py().import("builtins")?.call_method1(
                "staticmethod",
                (instance_method(
                    m,
                    "StarReelsViewV3",
                    "_bind_phase_a_summary_lineage",
                    wrap_pyfunction!(summary_lineage, m)?.into_any(),
                )?,),
            )?,
        )?;
        cls.setattr(
            "_bind_phase_a_review_authority",
            instance_method(
                m,
                "StarReelsViewV3",
                "_bind_phase_a_review_authority",
                wrap_pyfunction!(review_authority, m)?.into_any(),
            )?,
        )?;
        cls.setattr(
            "_bind_factory_receipt_provider_state",
            instance_method(
                m,
                "StarReelsViewV3",
                "_bind_factory_receipt_provider_state",
                wrap_pyfunction!(provider_state, m)?.into_any(),
            )?,
        )?;
    }
    crate::typed_fields::finish_exports(m, raw)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projection_approval_and_budget_evidence() {
        Python::attach(|py| -> PyResult<()> {
            let coverage = if let Some(file) = std::env::var_os("HIOB_CONTRACTS_COVERAGE_FILE") {
                let options = PyDict::new(py);
                options.set_item("data_file", file)?;
                options.set_item("source", ["hiob_contracts"])?;
                options.set_item("branch", true)?;
                let session = py
                    .import("coverage")?
                    .getattr("Coverage")?
                    .call((), Some(&options))?;
                session.call_method0("start")?;
                Some(session)
            } else {
                None
            };
            let model_result = crate::model_cases::check(
                &py.import(MOD)?,
                include_str!("../tests/native/star-reels-models.json"),
            );
            let receipt = py
                .import("hiob_contracts.storyboard_two_stage_v1")?
                .getattr("StoryboardImageSetReceiptV1")?
                .call_method0("model_construct")?;
            let bound =
                receipt.call_method1("binds_paid_operations", (py.None(), PyTuple::empty(py)))?;
            assert!(!bound.is_truthy()?);
            if let Some(session) = coverage {
                session.call_method0("stop")?;
                session.call_method0("save")?;
            }
            model_result
        })
        .unwrap();
    }
}
