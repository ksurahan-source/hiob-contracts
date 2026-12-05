use crate::{
    classes::instance_method,
    typed_fields::{field_method, imports, model_with_validators, schema, FieldMethod},
};
use pyo3::{
    exceptions::PyValueError,
    prelude::*,
    types::{PyDict, PyList, PySet, PyTuple},
};
use std::collections::{HashMap, HashSet};
type Obj<'p> = Bound<'p, PyAny>;
const MOD: &str = "hiob_contracts.ares_create_story_v4";
const REV: &str = "hiob_contracts.ares_script_revision_v1";
const UGC: [&str; 16] = [
    "scene",
    "scene",
    "tension",
    "tension",
    "bad_alternative",
    "bad_alternative",
    "urgent_moment",
    "urgent_moment",
    "proof",
    "proof",
    "objection",
    "objection",
    "transformation",
    "transformation",
    "offer_or_cta",
    "offer_or_cta",
];
const INFO: [&str; 12] = [
    "scene",
    "tension",
    "bad_alternative",
    "urgent_moment",
    "proof",
    "proof",
    "objection",
    "objection",
    "transformation",
    "transformation",
    "offer",
    "cta",
];
const REFS: [(&str, &str, &str); 5] = [
    ("janus_product_truth_ref", "janus", "product_truth"),
    ("karma_story_brief_ref", "karma", "story_brief"),
    ("parzifal_identity_lock_ref", "parzifal", "identity_lock"),
    ("artemis_evidence_bundle_ref", "artemis", "evidence_bundle"),
    ("metis_hook_directive_ref", "metis", "hook_directive"),
];
fn check(ok: bool, msg: impl Into<String>) -> PyResult<()> {
    if ok {
        Ok(())
    } else {
        Err(PyValueError::new_err(msg.into()))
    }
}
fn slots(mode: &str) -> PyResult<&'static [&'static str]> {
    match mode {
        "ugc_story" => Ok(&UGC),
        "info_short" => Ok(&INFO),
        _ => Err(PyValueError::new_err(
            "mode must be one of the Ares V4 production story modes",
        )),
    }
}
#[pyfunction]
fn story_slot_sequence_v4<'p>(py: Python<'p>, mode: &str) -> PyResult<Bound<'p, PyTuple>> {
    PyTuple::new(py, slots(mode)?)
}
const REF_FIELDS: [&str; 8] = [
    "producer",
    "artifact_type",
    "artifact_digest",
    "source_output_digest",
    "payload_digest",
    "receipt_id",
    "workspace_id",
    "run_id",
];
fn sha<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    v.py()
        .import("hiob_contracts.factory")?
        .call_method1("sha256_digest", (v,))
}
fn receipt<'p>(py: Python<'p>, values: [&Obj<'p>; 8]) -> PyResult<Obj<'p>> {
    let d = PyDict::new(py);
    d.set_item("contract_version", "AresStoryAuthorityRefReceipt.v4")?;
    for (k, v) in REF_FIELDS.into_iter().zip(values) {
        d.set_item(k, v)?;
    }
    sha(d.as_any())
}
#[allow(clippy::too_many_arguments)]
#[pyfunction(signature=(*,producer,artifact_type,artifact_digest,source_output_digest,payload_digest,receipt_id,workspace_id,run_id))]
fn story_authority_ref_receipt_digest_v4<'p>(
    producer: &Obj<'p>,
    artifact_type: &Obj<'p>,
    artifact_digest: &Obj<'p>,
    source_output_digest: &Obj<'p>,
    payload_digest: &Obj<'p>,
    receipt_id: &Obj<'p>,
    workspace_id: &Obj<'p>,
    run_id: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    receipt(
        producer.py(),
        [
            producer,
            artifact_type,
            artifact_digest,
            source_output_digest,
            payload_digest,
            receipt_id,
            workspace_id,
            run_id,
        ],
    )
}
#[pyfunction]
fn bind_ref<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(obj.py());
    for k in REF_FIELDS {
        kw.set_item(k, obj.getattr(k)?)?;
    }
    let expected = obj.py().import(MOD)?.call_method(
        "story_authority_ref_receipt_digest_v4",
        (),
        Some(&kw),
    )?;
    check(
        obj.getattr("receipt_digest")?.eq(expected)?,
        "receipt_digest must bind the canonical V4 authority reference",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn owners<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    for (key, p, k) in REFS {
        let r = obj.getattr(key)?;
        check(
            r.getattr("producer")?.eq(p)? && r.getattr("artifact_type")?.eq(k)?,
            format!("{key} must be issued by {p} as {k}"),
        )?;
    }
    Ok(obj.clone())
}
fn member_ids(obj: &Obj<'_>, field: &str) -> PyResult<HashSet<String>> {
    obj.try_iter()?
        .map(|v| v?.getattr(field)?.extract())
        .collect()
}
fn strings(obj: &Obj<'_>, field: &str) -> PyResult<HashSet<String>> {
    obj.getattr(field)?
        .try_iter()?
        .map(|v| v?.extract())
        .collect()
}
#[pyfunction]
fn evidence<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let anchors = obj.getattr("anchors")?;
    for k in ["anchor_id", "claim_id"] {
        check(
            member_ids(&anchors, k)?.len() == anchors.len()?,
            format!("Artemis evidence {k} values must be unique"),
        )?;
    }
    Ok(obj.clone())
}
fn check_seal(obj: &Obj<'_>, field: &str, msg: &str) -> PyResult<()> {
    let kw = PyDict::new(obj.py());
    kw.set_item("exclude", PySet::new(obj.py(), [field])?)?;
    let expected =
        obj.py()
            .import(REV)?
            .call_method("canonical_contract_digest_v1", (obj,), Some(&kw))?;
    check(obj.getattr(field)?.eq(expected)?, msg)
}
#[pyfunction]
fn hook<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    check_seal(
        obj,
        "directive_digest",
        "directive_digest must bind the canonical Ares V4 Metis hook line",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn beat_ids<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    for (key, msg) in [
        ("used_claim_ids", "used_claim_ids must not repeat a claim"),
        (
            "addresses_anchor_ids",
            "addresses_anchor_ids must not repeat an anchor",
        ),
    ] {
        check(strings(obj, key)?.len() == obj.getattr(key)?.len()?, msg)?;
    }
    Ok(obj.clone())
}
#[pyfunction]
fn fixed_slots<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let mode: String = obj.getattr("mode")?.extract()?;
    let expected = slots(&mode)?;
    let beats = obj.getattr("beats")?;
    check(
        beats.len()? == expected.len(),
        format!("{mode} requires exactly {} story beats", expected.len()),
    )?;
    for (i, (beat, stage)) in beats.try_iter()?.zip(expected.iter()).enumerate() {
        let beat = beat?;
        check(
            beat.getattr("beat_index")?.eq(i)?,
            "story beat indices must be exactly 0..N-1",
        )?;
        for key in ["arc_stage", "story_function"] {
            check(
                beat.getattr(key)?.eq(*stage)?,
                format!("beat {i} {key} must be {stage} for {mode}"),
            )?;
        }
    }
    let anchors = obj.getattr("karma_objection_anchors")?;
    check(
        member_ids(&anchors, "anchor_id")?.len() == anchors.len()?,
        "Karma objection anchor_id values must be unique",
    )?;
    check_seal(
        obj,
        "story_brief_digest",
        "story_brief_digest must bind the canonical Ares V4 narrative brief",
    )?;
    Ok(obj.clone())
}
#[pyfunction(signature=(beat,*,evidence_claim_ids,evidence_anchor_ids,objection_anchor_ids))]
fn _assert_story_beat_authority(
    beat: &Obj<'_>,
    evidence_claim_ids: HashSet<String>,
    evidence_anchor_ids: HashSet<String>,
    objection_anchor_ids: HashSet<String>,
) -> PyResult<()> {
    beat_authority(
        beat,
        &evidence_claim_ids,
        &evidence_anchor_ids,
        &objection_anchor_ids,
    )
}
fn beat_authority(
    beat: &Obj<'_>,
    claims: &HashSet<String>,
    evidence: &HashSet<String>,
    objections: &HashSet<String>,
) -> PyResult<()> {
    let used = strings(beat, "used_claim_ids")?;
    check(
        used.is_subset(claims),
        "used_claim_ids must be sealed Artemis claim ids",
    )?;
    let anchors = strings(beat, "addresses_anchor_ids")?;
    match beat
        .getattr("story_function")?
        .extract::<String>()?
        .as_str()
    {
        "proof" => {
            check(
                !used.is_empty(),
                "proof stage requires at least one used_claim_id",
            )?;
            check(
                !anchors.is_empty() && anchors.is_subset(evidence),
                "proof stage must address at least one Artemis evidence anchor",
            )
        }
        "objection" => check(
            !anchors.is_empty() && anchors.is_subset(objections),
            "objection stage must address at least one Karma objection anchor",
        ),
        _ => check(
            anchors.is_empty(),
            "only proof and objection stages may address authority anchors",
        ),
    }
}
#[pyfunction]
fn request_scope(obj: &Obj<'_>) -> PyResult<()> {
    let authority = obj.getattr("authority")?;
    let scope = obj.getattr("scope")?;
    for (field, _, _) in REFS {
        let r = authority.getattr(field)?;
        for k in ["workspace_id", "run_id"] {
            check(
                r.getattr(k)?.eq(scope.getattr(k)?)?,
                format!("authority ref {k} must match request scope"),
            )?;
        }
    }
    Ok(())
}
#[pyfunction]
fn request_payloads(obj: &Obj<'_>) -> PyResult<()> {
    let authority = obj.getattr("authority")?;
    let kw = PyDict::new(obj.py());
    kw.set_item("mode", "json")?;
    for (refname, name, key, label) in [
        (
            "artemis_evidence_bundle_ref",
            "evidence_bundle",
            "evidence_bundle_digest",
            "evidence bundle",
        ),
        (
            "karma_story_brief_ref",
            "narrative_brief",
            "story_brief_digest",
            "narrative brief",
        ),
        (
            "metis_hook_directive_ref",
            "hook_directive",
            "directive_digest",
            "hook directive",
        ),
    ] {
        let reference = authority.getattr(refname)?;
        let value = obj.getattr(name)?;
        check(
            reference
                .getattr("artifact_digest")?
                .eq(value.getattr(key)?)?,
            format!("{refname}.artifact_digest must match {label}"),
        )?;
        check(
            reference
                .getattr("payload_digest")?
                .eq(sha(&value.call_method("model_dump", (), Some(&kw))?)?)?,
            format!("{refname}.payload_digest must bind {label}"),
        )?;
    }
    Ok(())
}
#[pyfunction]
fn request_beats(obj: &Obj<'_>) -> PyResult<()> {
    let evidence = obj.getattr("evidence_bundle")?.getattr("anchors")?;
    let mut claim_anchors = HashMap::<String, String>::new();
    for v in evidence.try_iter()? {
        let v = v?;
        claim_anchors.insert(
            v.getattr("claim_id")?.extract()?,
            v.getattr("anchor_id")?.extract()?,
        );
    }
    let anchors = claim_anchors.values().cloned().collect::<HashSet<_>>();
    let claims = claim_anchors.keys().cloned().collect();
    let brief = obj.getattr("narrative_brief")?;
    let objections = member_ids(&brief.getattr("karma_objection_anchors")?, "anchor_id")?;
    check(
        anchors.is_disjoint(&objections),
        "Artemis and Karma anchor_id values must not overlap",
    )?;
    for v in brief.getattr("beats")?.try_iter()? {
        let v = v?;
        beat_authority(&v, &claims, &anchors, &objections)?;
        if v.getattr("story_function")?.eq("proof")? {
            let addressed = strings(&v, "addresses_anchor_ids")?;
            for claim in strings(&v, "used_claim_ids")? {
                check(
                    addressed.contains(&claim_anchors[&claim]),
                    "proof stage must address the Artemis evidence anchor for each used claim",
                )?;
            }
        }
    }
    Ok(())
}
#[pyfunction]
fn request<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    request_scope(obj)?;
    request_payloads(obj)?;
    request_beats(obj)?;
    Ok(obj.clone())
}
#[pyfunction]
fn to_tuple<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    if value.is_instance_of::<PyList>() {
        value.py().get_type::<PyTuple>().call1((value,))
    } else {
        Ok(value.clone())
    }
}
#[pyfunction]
fn ares_create_story_request_v4_schema_descriptor(py: Python<'_>) -> PyResult<Obj<'_>> {
    py.import("json")?.call_method1(
        "loads",
        (include_str!("schema/ares_story_descriptor.json"),),
    )
}
#[pyfunction]
fn ares_create_story_request_v4_schema_digest(py: Python<'_>) -> PyResult<Obj<'_>> {
    sha(&ares_create_story_request_v4_schema_descriptor(py)?)
}
#[pyfunction]
fn request_content_digest_v4<'p>(request: &Obj<'p>) -> PyResult<Obj<'p>> {
    request
        .py()
        .import(REV)?
        .call_method1("canonical_contract_digest_v1", (request,))
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    imports(m, "typing", &["Any", "Literal"])?;
    imports(
        m,
        "pydantic",
        &["BaseModel", "Field", "field_validator", "model_validator"],
    )?;
    imports(
        m,
        REV,
        &[
            "DigestStr",
            "NonBlankStr",
            "NonNegativeInt",
            "_FROZEN_STRICT",
            "canonical_contract_digest_v1",
        ],
    )?;
    imports(m, "hiob_contracts.factory", &["sha256_digest"])?;
    m.add("UGC_STORY_SLOT_SEQUENCE_V4", PyTuple::new(m.py(), UGC)?)?;
    m.add("INFO_SHORT_SLOT_SEQUENCE_V4", PyTuple::new(m.py(), INFO)?)?;
    macro_rules! export{($($f:ident),*)=>{$(m.add_function(wrap_pyfunction!($f,m)?)?;)*};}
    export!(
        story_slot_sequence_v4,
        story_authority_ref_receipt_digest_v4,
        _assert_story_beat_authority,
        ares_create_story_request_v4_schema_descriptor,
        ares_create_story_request_v4_schema_digest,
        request_content_digest_v4
    );
    let raw = include_str!("schema/ares_create_story_v4.json");
    let specs = schema(m, raw)?;
    for (name, after, fieldmethod, fields) in [
        ("AresStoryRequestScopeV4", None, "", &[][..]),
        (
            "AresStoryAuthorityRefV4",
            Some(("_bind_receipt_subject", wrap_pyfunction!(bind_ref, m)?)),
            "",
            &[][..],
        ),
        (
            "AresStoryAuthorityBundleV4",
            Some((
                "_require_correct_producer_owners",
                wrap_pyfunction!(owners, m)?,
            )),
            "",
            &[][..],
        ),
        ("AresStoryEvidenceAnchorV4", None, "", &[][..]),
        (
            "AresStoryEvidenceBundleV4",
            Some((
                "_require_unique_anchor_and_claim_ids",
                wrap_pyfunction!(evidence, m)?,
            )),
            "_anchors_to_tuple",
            &["anchors"][..],
        ),
        (
            "AresStoryHookDirectiveV4",
            Some(("_bind_canonical_hook_line", wrap_pyfunction!(hook, m)?)),
            "",
            &[][..],
        ),
        ("AresKarmaObjectionAnchorV4", None, "", &[][..]),
        (
            "AresStoryBeatV4",
            Some(("_require_unique_ids", wrap_pyfunction!(beat_ids, m)?)),
            "_ids_to_tuple",
            &["used_claim_ids", "addresses_anchor_ids"][..],
        ),
        (
            "AresStoryNarrativeBriefV4",
            Some((
                "_bind_fixed_slots_and_digest",
                wrap_pyfunction!(fixed_slots, m)?,
            )),
            "_to_tuple",
            &["beats", "karma_objection_anchors"][..],
        ),
        (
            "AresCreateStoryRequestV4",
            Some((
                "_bind_authority_scope_anchors_and_payloads",
                wrap_pyfunction!(request, m)?,
            )),
            "",
            &[][..],
        ),
    ] {
        let validators = PyDict::new(m.py());
        if !fields.is_empty() {
            field_method(
                m,
                name,
                &validators,
                fieldmethod,
                fields,
                FieldMethod::Validate("before"),
                wrap_pyfunction!(to_tuple, m)?,
            )?;
        }
        model_with_validators(m, &specs, name, after, &validators)?;
    }
    let name = "AresCreateStoryRequestV4";
    for (method, func) in [
        (
            "_assert_authority_scope",
            wrap_pyfunction!(request_scope, m)?,
        ),
        (
            "_assert_payload_bindings",
            wrap_pyfunction!(request_payloads, m)?,
        ),
        (
            "_assert_beat_authority",
            wrap_pyfunction!(request_beats, m)?,
        ),
    ] {
        m.getattr(name)?
            .setattr(method, instance_method(m, name, method, func.into_any())?)?;
    }
    crate::typed_fields::finish_exports(m, raw)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn typed<'p>(module: &Bound<'p, PyModule>, node: &Obj<'p>) -> PyResult<Obj<'p>> {
        if let Ok(d) = node.cast::<PyDict>() {
            if let Some(model) = d.get_item("$model")? {
                let kw = PyDict::new(module.py());
                for (k, value) in node.get_item("fields")?.cast::<PyDict>()?.iter() {
                    kw.set_item(k, typed(module, &value)?)?;
                }
                return module.getattr(model.extract::<String>()?)?.call_method(
                    "model_construct",
                    (),
                    Some(&kw),
                );
            }
            if let Some(values) = d.get_item("$tuple")? {
                let it = values
                    .try_iter()?
                    .map(|v| typed(module, &v?))
                    .collect::<PyResult<Vec<_>>>()?;
                return Ok(PyTuple::new(module.py(), it)?.into_any());
            }
        }
        Ok(node.clone())
    }
    #[test]
    fn story_mode_anchors_and_claims_keep_all_five_authorities_in_scope() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import("hiob_contracts.ares_create_story_v4")?;
            let golden = py
                .import("json")?
                .call_method1("loads", (include_str!("../tests/native/ares-story.json"),))?;
            let copy = py.import("copy")?;
            for case in golden.get_item("cases")?.try_iter()? {
                let case = case?;
                let class: String = case.get_item("class")?.extract()?;
                let method: String = case.get_item("method")?.extract()?;
                let root = golden
                    .get_item("roots")?
                    .get_item(format!("{class}:{method}"))?;
                let mut v = copy.call_method1("deepcopy", (root,))?;
                for edit in case.get_item("edits")?.try_iter()? {
                    let edit = edit?;
                    let path = edit.get_item(0)?;
                    if path.len()? == 0 {
                        v = edit.get_item(1)?;
                        continue;
                    }
                    let mut parent = v.clone();
                    for i in 0..path.len()? - 1 {
                        parent = parent.get_item(path.get_item(i)?)?;
                    }
                    parent.set_item(path.get_item(path.len()? - 1)?, edit.get_item(1)?)?;
                }
                let result = if method == "model_validate" {
                    m.getattr(class)?.call_method1("model_validate", (&v,))
                } else {
                    typed(&m, &v)?.call_method0(&method)
                };
                if let Some(error) = case.cast::<PyDict>()?.get_item("message")? {
                    assert!(
                        result
                            .unwrap_err()
                            .to_string()
                            .contains(&error.extract::<String>()?),
                        "{method}: {error}"
                    );
                } else {
                    let out = result?;
                    if let Some(digest) = case.cast::<PyDict>()?.get_item("digest")? {
                        assert!(m
                            .call_method1("request_content_digest_v4", (&out,))?
                            .eq(digest)?);
                    }
                    if method == "model_validate" {
                        assert!(out.getattr("scope")?.setattr("run_id", "changed").is_err());
                    }
                }
            }
            assert!(m
                .call_method1("story_slot_sequence_v4", ("one-beat",))
                .is_err());
            assert_eq!(
                m.call_method1("story_slot_sequence_v4", ("ugc_story",))?
                    .len()?,
                16
            );
            assert_eq!(
                m.call_method1("story_slot_sequence_v4", ("info_short",))?
                    .len()?,
                12
            );
            Ok(())
        })
        .unwrap()
    }
}
