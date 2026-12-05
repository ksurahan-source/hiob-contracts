use pyo3::{
    prelude::*,
    types::{PyDict, PyList, PyTuple},
};

type Obj<'p> = Bound<'p, PyAny>;

/// Restore the original SDK input, including historically accepted tuples and
/// deliberately invalid model copies whose individual guards are being checked.
pub(crate) fn check(module: &Bound<'_, PyModule>, fixture: &str) -> PyResult<()> {
    let py = module.py();
    let json = py.import("json")?;
    let data = json.call_method1("loads", (fixture,))?;
    let objects = restore(&data)?;
    for row in data.get_item("cases")?.try_iter()? {
        let row = row?.cast_into::<PyDict>()?;
        let item = |k: &str| -> PyResult<Obj<'_>> {
            objects.get_item(row.as_any().get_item(k)?.extract::<usize>()?)
        };
        let arg = item("arg")?;
        let how = row.as_any().get_item("method")?.extract::<String>()?;
        let kw = item("kw")?.cast_into::<PyDict>()?;
        let class = row.as_any().get_item("class")?.extract::<String>()?;
        let actual = if how == "model_validate" || row.contains("base_method")? {
            module.getattr(&class)?.call_method(&how, (arg,), Some(&kw))
        } else {
            if row.contains("args")? {
                arg.call_method(&how, item("args")?.cast_into::<PyTuple>()?, Some(&kw))
            } else {
                arg.call_method(&how, (), Some(&kw))
            }
        };
        if let Some(message) = row.get_item("error")? {
            assert!(
                actual
                    .unwrap_err()
                    .to_string()
                    .contains(&message.extract::<String>()?),
                "{class}.{how}: {message}"
            );
        } else {
            let actual = actual?;
            let expected = item("result")?;
            if expected.hasattr("model_dump")? {
                let options = PyDict::new(py);
                options.set_item("mode", "json")?;
                assert!(
                    actual
                        .call_method("model_dump", (), Some(&options))?
                        .eq(expected.call_method("model_dump", (), Some(&options))?)?,
                    "{class}.{how}"
                );
            } else {
                assert!(actual.eq(expected)?, "{class}.{how}");
            }
        }
    }
    Ok(())
}

fn restore<'p>(data: &Obj<'p>) -> PyResult<Bound<'p, PyList>> {
    let py = data.py();
    let objects = PyList::empty(py);
    for row in data.get_item("pool")?.try_iter()? {
        let row = row?;
        let lookup = |i: &Obj<'_>| objects.get_item(i.extract::<usize>()?);
        let value = match row.get_item(0)?.extract::<String>()?.as_str() {
            "value" => row.get_item(1)?,
            "list" | "tuple" | "set" | "frozenset" => {
                let mut items = Vec::new();
                for i in row.get_item(1)?.try_iter()? {
                    items.push(lookup(&i?)?);
                }
                if row.get_item(0)?.eq("tuple")? {
                    PyTuple::new(py, items)?.into_any()
                } else if row.get_item(0)?.eq("list")? {
                    PyList::new(py, items)?.into_any()
                } else {
                    py.import("builtins")?
                        .getattr(row.get_item(0)?.extract::<String>()?)?
                        .call1((PyList::new(py, items)?,))?
                }
            }
            "dict" => {
                let d = PyDict::new(py);
                for (k, i) in row.get_item(1)?.cast::<PyDict>()? {
                    d.set_item(k, lookup(&i)?)?;
                }
                d.into_any()
            }
            "class" => py
                .import(row.get_item(1)?.extract::<String>()?)?
                .getattr(row.get_item(2)?.extract::<String>()?)?,
            "object" => py.import("builtins")?.call_method0("object")?,
            "datetime" => py
                .import("datetime")?
                .getattr("datetime")?
                .call_method1("fromisoformat", (row.get_item(1)?,))?,
            "bytes" => py
                .import("builtins")?
                .getattr("bytes")?
                .call_method1("fromhex", (row.get_item(1)?,))?,
            "enum" => py
                .import(row.get_item(1)?.extract::<String>()?)?
                .getattr(row.get_item(2)?.extract::<String>()?)?
                .call1((lookup(&row.get_item(3)?)?,))?,
            "namespace" => {
                let kw = PyDict::new(py);
                for (k, i) in row.get_item(1)?.cast::<PyDict>()? {
                    kw.set_item(k, lookup(&i)?)?;
                }
                py.import("types")?
                    .getattr("SimpleNamespace")?
                    .call((), Some(&kw))?
            }
            "model" | "dataclass" => {
                let cls = py
                    .import(row.get_item(1)?.extract::<String>()?)?
                    .getattr(row.get_item(2)?.extract::<String>()?)?;
                let kw = PyDict::new(py);
                for (k, i) in row.get_item(3)?.cast::<PyDict>()? {
                    kw.set_item(k, lookup(&i)?)?;
                }
                if row.get_item(0)?.eq("dataclass")? {
                    cls.call((), Some(&kw))?
                } else {
                    cls.call_method("model_construct", (), Some(&kw))?
                }
            }
            other => panic!("unknown fixture type {other}"),
        };
        objects.append(value)?;
    }
    Ok(objects)
}
#[test]
fn sdk_foundation_public_calls() {
    Python::attach(|py| -> PyResult<()> {
        let data = py.import("json")?.call_method1(
            "loads",
            (include_str!("../tests/native/sdk-foundation.json"),),
        )?;
        let objects = restore(&data)?;
        for entry in data.get_item("cases")?.try_iter()? {
            let entry = entry?.cast_into::<PyDict>()?;
            let item = |v: &Obj<'_>| objects.get_item(v.extract::<usize>()?);
            let get = |name: &str| entry.as_any().get_item(name);
            let module = py.import(get("module")?.extract::<String>()?)?;
            let name = get("call")?.extract::<String>()?;
            let desc = get("test")?.extract::<String>()?;
            let mut parts = name.split('.');
            let owner = parts.next().unwrap();
            let target = if let Some(this) = entry.get_item("self")? {
                let obj = item(&this)?;
                obj.getattr(parts.next().unwrap())?
            } else if let Some(method) = parts.next() {
                module.getattr(owner)?.getattr(method)?
            } else {
                module.getattr(owner)?
            };
            let digest_patch = if let Some(value) = entry.get_item("digest_override")? {
                let kw = PyDict::new(py);
                kw.set_item("return_value", value)?;
                let patch = py.import("unittest.mock")?.getattr("patch")?.call(
                    ("hiob_contracts.ares_create_script_v2.canonical_contract_digest_v1",),
                    Some(&kw),
                )?;
                patch.call_method0("start")?;
                Some(patch)
            } else {
                None
            };
            let result = if entry
                .get_item("property")?
                .is_some_and(|p| p.is_truthy().unwrap_or(false))
            {
                Ok(target)
            } else {
                let mut args = Vec::new();
                for v in get("args")?.try_iter()? {
                    args.push(item(&v?)?);
                }
                let kw = PyDict::new(py);
                for (k, v) in get("kwargs")?.cast::<PyDict>()? {
                    kw.set_item(k, item(&v)?)?;
                }
                target.call(PyTuple::new(py, args)?, Some(&kw))
            };
            if let Some(patch) = digest_patch {
                patch.call_method0("stop")?;
            }
            if let Some(error) = entry.get_item("error")? {
                let err = result.expect_err(&desc);
                assert_eq!(
                    err.get_type(py).name()?.to_str()?,
                    error.get_item(0)?.extract::<String>()?,
                    "{desc}: {name}"
                );
                assert_eq!(
                    err.value(py).str()?.to_str()?,
                    error.get_item(1)?.extract::<String>()?,
                    "{desc}: {name}"
                );
            } else {
                let actual = result.unwrap_or_else(|e| panic!("{desc}: {name}: {e}"));
                assert!(actual.eq(item(&get("result")?)?)?, "{desc}: {name}");
            }
        }
        Ok(())
    })
    .unwrap();
}

#[test]
fn frozen_records_iterators_and_backend_abstract_methods() {
    Python::attach(|py| -> PyResult<()> {
        let data = py.import("json")?.call_method1(
            "loads",
            (include_str!("../tests/native/sdk-foundation.json"),),
        )?;
        let objects = restore(&data)?;
        let mut checked = std::collections::HashSet::new();
        for obj in objects.iter() {
            let name = obj.get_type().name()?.to_str()?.to_owned();
            if !checked.insert(name.clone()) {
                continue;
            }
            match name.as_str() {
                "BeatPersonas" | "ShotList" => {
                    let members = obj.getattr(if name == "BeatPersonas" {
                        "personas"
                    } else {
                        "shots"
                    })?;
                    assert_eq!(obj.len()?, members.len()?);
                    assert!(py
                        .import("builtins")?
                        .call_method1("tuple", (&obj,))?
                        .eq(members)?);
                }
                "AudioClip" | "KlingVideo" | "Heroine" | "FeedbackSignal" => {
                    let field = match name.as_str() {
                        "AudioClip" | "KlingVideo" => "beat_index",
                        "Heroine" => "visual_style",
                        _ => "run_id",
                    };
                    assert!(obj.setattr(field, py.None()).unwrap_err().is_instance(
                        py,
                        &py.import("dataclasses")?.getattr("FrozenInstanceError")?
                    ));
                }
                _ => {}
            }
        }
        for name in [
            "BeatPersonas",
            "ShotList",
            "AudioClip",
            "KlingVideo",
            "Heroine",
            "FeedbackSignal",
        ] {
            assert!(checked.contains(name));
        }
        let base = py
            .import("hiob_contracts.execution_backend")?
            .getattr("ExecutionBackend")?;
        assert!(base.call0().is_err());
        for name in ["is_configured", "submit", "status", "cancel"] {
            let f = base.getattr(name)?;
            let result = if name == "is_configured" {
                f.call1((py.None(),))
            } else {
                f.call1((py.None(), py.None()))
            };
            assert!(result
                .unwrap_err()
                .is_instance_of::<pyo3::exceptions::PyNotImplementedError>(py));
        }
        Ok(())
    })
    .unwrap();
}
