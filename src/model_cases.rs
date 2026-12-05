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
    let objects = PyList::empty(py);
    for row in data.get_item("pool")?.try_iter()? {
        let row = row?;
        let lookup = |i: &Obj<'_>| objects.get_item(i.extract::<usize>()?);
        let value = match row.get_item(0)?.extract::<String>()?.as_str() {
            "value" => row.get_item(1)?,
            "list" | "tuple" => {
                let mut items = Vec::new();
                for i in row.get_item(1)?.try_iter()? {
                    items.push(lookup(&i?)?);
                }
                if row.get_item(0)?.eq("tuple")? {
                    PyTuple::new(py, items)?.into_any()
                } else {
                    PyList::new(py, items)?.into_any()
                }
            }
            "dict" => {
                let d = PyDict::new(py);
                for (k, i) in row.get_item(1)?.cast::<PyDict>()? {
                    d.set_item(k, lookup(&i)?)?;
                }
                d.into_any()
            }
            "model" => {
                let cls = py
                    .import(row.get_item(1)?.extract::<String>()?)?
                    .getattr(row.get_item(2)?.extract::<String>()?)?;
                let kw = PyDict::new(py);
                for (k, i) in row.get_item(3)?.cast::<PyDict>()? {
                    kw.set_item(k, lookup(&i)?)?;
                }
                cls.call_method("model_construct", (), Some(&kw))?
            }
            other => panic!("unknown fixture type {other}"),
        };
        objects.append(value)?;
    }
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
