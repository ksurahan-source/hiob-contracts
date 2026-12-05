use crate::digest::{is_digest, sha256_digest};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyString};

const VERSION: &str = "CharacterIdentityBinding.v1";

fn text<'py>(v: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    if !v.is_truthy()? {
        return Ok(PyString::new(v.py(), "").into_any());
    }
    v.str()?.call_method0("strip")
}

#[pyfunction]
fn _required_text<'py>(value: &Bound<'py, PyAny>, field: &str) -> PyResult<Bound<'py, PyAny>> {
    let value = text(value)?;
    if !value.is_truthy()? {
        return Err(PyValueError::new_err(format!("{field} is required")));
    }
    Ok(value)
}

#[pyfunction(signature=(*,subject_id,face_id,voice_id))]
fn character_identity_binding_payload_v1<'py>(
    subject_id: &Bound<'py, PyAny>,
    face_id: &Bound<'py, PyAny>,
    voice_id: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(subject_id.py());
    d.set_item("contract_version", VERSION)?;
    for (field, value) in [
        ("subject_id", subject_id),
        ("face_id", face_id),
        ("voice_id", voice_id),
    ] {
        d.set_item(field, _required_text(value, field)?)?
    }
    Ok(d)
}

#[pyfunction(signature=(*,subject_id,face_id,voice_id))]
fn derive_character_identity_binding_digest_v1(
    subject_id: &Bound<'_, PyAny>,
    face_id: &Bound<'_, PyAny>,
    voice_id: &Bound<'_, PyAny>,
) -> PyResult<String> {
    sha256_digest(character_identity_binding_payload_v1(subject_id, face_id, voice_id)?.as_any())
}

#[pyfunction(signature=(*,subject_id,face_id,voice_id,identity_binding_digest))]
fn character_identity_binding_errors_v1(
    subject_id: &Bound<'_, PyAny>,
    face_id: &Bound<'_, PyAny>,
    voice_id: &Bound<'_, PyAny>,
    identity_binding_digest: &Bound<'_, PyAny>,
) -> PyResult<Vec<&'static str>> {
    let face = text(face_id)?.is_truthy()?;
    let voice = text(voice_id)?.is_truthy()?;
    let digest = text(identity_binding_digest)?.is_truthy()?;
    if !face && !voice && !digest {
        return Ok(vec![]);
    }
    if !face || !voice {
        return Ok(vec!["face_id and voice_id must be sealed together"]);
    }
    if !digest || !is_digest(identity_binding_digest.str()?.as_any())? {
        return Ok(vec![
            "identity_binding_digest is required for sealed face_id + voice_id",
        ]);
    }
    let expected = derive_character_identity_binding_digest_v1(
        subject_id,
        face_id.str()?.as_any(),
        voice_id.str()?.as_any(),
    )?;
    if !identity_binding_digest.eq(expected)? {
        return Ok(vec![
            "identity_binding_digest does not match subject_id + face_id + voice_id",
        ]);
    }
    Ok(vec![])
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("CONTRACT_VERSION", VERSION)?;

    m.add_function(wrap_pyfunction!(_required_text, m)?)?;
    m.add_function(wrap_pyfunction!(character_identity_binding_payload_v1, m)?)?;
    m.add_function(wrap_pyfunction!(
        derive_character_identity_binding_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(character_identity_binding_errors_v1, m)?)?;
    m.setattr(
        "__all__",
        vec![
            "character_identity_binding_payload_v1",
            "derive_character_identity_binding_digest_v1",
            "character_identity_binding_errors_v1",
        ],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn face_and_voice_bind_the_same_subject_for_element_locks_and_ares() {
        Python::attach(|py| -> PyResult<()> {
            let sdk = py.import("hiob_contracts")?;
            let binding = PyDict::new(py);
            binding.set_item("subject_id", "mom")?;
            binding.set_item("face_id", "face-mom-1")?;
            binding.set_item("voice_id", "tc_voice_mom_1")?;
            let digest = sdk.call_method(
                "derive_character_identity_binding_digest_v1",
                (),
                Some(&binding),
            )?;
            let subject = binding.call_method1("pop", ("subject_id",))?;
            binding.set_item("identity_binding_digest", &digest)?;
            let chars = PyDict::new(py);
            chars.set_item(&subject, &binding)?;
            let payload = PyDict::new(py);
            payload.set_item("characters", chars)?;
            let locks = sdk
                .getattr("ElementLocks")?
                .call_method1("from_dict", (&payload,))?;
            let serialized = locks
                .call_method0("to_dict")?
                .get_item("characters")?
                .get_item(&subject)?;
            let expected = binding.copy()?;
            for k in ["hero_cut", "voice_persona"] {
                expected.set_item(k, py.None())?;
            }
            for k in ["sheet", "wardrobe"] {
                expected.set_item(k, PyDict::new(py))?;
            }
            assert!(serialized.eq(expected)?);
            let slot = sdk.getattr("AresSpeakerSlotV2")?;
            let lock = sdk.getattr("CharacterLock")?;
            for primary in [true, false] {
                let schema = if primary { &slot } else { &lock };
                let full = binding.copy()?;
                if primary {
                    full.set_item("role", "lead")?;
                    full.set_item("display_name", "수영하는 엄마")?;
                    full.set_item("subject_id", &subject)?;
                } else {
                    full.set_item("persona_id", &subject)?;
                }
                let good = schema.call((), Some(&full))?;
                assert!(good.getattr("identity_binding_digest")?.eq(&digest)?);
                if !primary {
                    assert!(good.call_method0("validate")?.is_empty()?);
                    assert!(good.eq(locks.call_method1("character", (&subject,))?)?);
                }
                for missing in [
                    vec!["voice_id", "identity_binding_digest"],
                    vec!["face_id", "identity_binding_digest"],
                    vec!["identity_binding_digest"],
                    vec![],
                ] {
                    let changed = full.copy()?;
                    if missing.is_empty() {
                        changed.set_item(
                            "identity_binding_digest",
                            format!("sha256:{}", "0".repeat(64)),
                        )?;
                    } else {
                        for k in missing {
                            changed.del_item(k)?;
                        }
                    }
                    let result = schema.call((), Some(&changed));
                    if primary {
                        assert!(result.is_err())
                    } else {
                        assert!(!result?.call_method0("validate")?.is_empty()?);
                    }
                }
            }
            Ok(())
        })
        .unwrap()
    }
}
