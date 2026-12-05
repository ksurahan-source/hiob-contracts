use pyo3::exceptions::PyAttributeError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PySet, PyString};

#[pyfunction]
fn resolve<'py>(
    module: &Bound<'py, PyModule>,
    exports: &Bound<'py, PyDict>,
    name: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let Some(entry) = exports.get_item(name)? else {
        return Err(PyAttributeError::new_err(format!(
            "module '{}' has no attribute '{name}'",
            module.name()?
        )));
    };
    let source = module
        .py()
        .import(entry.get_item(0)?.extract::<String>()?)?;
    let field = entry.get_item(1)?;
    let value = if field.is_none() {
        source.into_any()
    } else {
        source.getattr(field.extract::<String>()?)?
    };
    module.setattr(name, &value)?;
    Ok(value)
}
#[pyfunction]
fn names<'py>(
    module: &Bound<'py, PyModule>,
    exports: &Bound<'py, PyDict>,
) -> PyResult<Bound<'py, PyAny>> {
    let union = PySet::new(module.py(), module.dict().keys())?;
    for (key, _) in exports.iter() {
        union.add(key)?;
    }
    module
        .py()
        .import("builtins")?
        .call_method1("sorted", (union,))
}

pub fn register(m: &Bound<'_, PyModule>, schema: &str) -> PyResult<()> {
    let py = m.py();
    let api = py.import("json")?.call_method1("loads", (schema,))?;
    m.setattr("__doc__", api.get_item("doc")?)?;
    let exports = PyDict::new(py);
    let pkg = m.name()?.extract::<String>()?;
    for action in api.get_item("actions")?.try_iter()? {
        let action = action?;
        let name = action.get_item(1)?.extract::<String>()?;
        let value = action.get_item(2)?;
        if action.get_item(0)?.eq("constant")? {
            m.setattr(name, value)?;
            continue;
        }
        if let Some(child) = name
            .strip_prefix(&format!("{pkg}."))
            .and_then(|name| name.split('.').next())
        {
            exports.set_item(child, (format!("{pkg}.{child}"), py.None()))?;
        }
        for entry in value.try_iter()? {
            let entry = entry?;
            let (field, alias) = if entry.is_instance_of::<PyString>() {
                let n = entry.extract::<String>()?;
                (n.clone(), n)
            } else {
                (entry.get_item(0)?.extract()?, entry.get_item(1)?.extract()?)
            };
            exports.set_item(alias, (&name, field))?;
        }
    }
    if !exports.is_empty() {
        let partial = py.import("functools")?.getattr("partial")?;
        m.setattr(
            "__getattr__",
            partial.call1((wrap_pyfunction!(resolve, m)?, m, &exports))?,
        )?;
        m.setattr(
            "__dir__",
            partial.call1((wrap_pyfunction!(names, m)?, m, &exports))?,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    #[test]
    fn installed_packages_keep_the_original_ordered_exports() {
        Python::attach(|py| -> PyResult<()> {
            for (module, expected) in [
                (
                    "hiob_contracts",
                    "327d888a8095afe7c2f384b587129d1d172a6cb23bb05b588ad69249ea26ba05",
                ),
                (
                    "hiob_contracts.factory",
                    "568c7e1f6abb52292a4d5594a6ee234d044a94005d5b8b0706e5f77337a13e2e",
                ),
                (
                    "hiob_contracts.planets.ares",
                    "74a808d4be9440bf889f8b788aa12378fe9a6bad2a821e4d2b0281e710a6568f",
                ),
            ] {
                let pkg = py.import(module)?;
                let loader = py
                    .import("importlib.machinery")?
                    .getattr("ExtensionFileLoader")?;
                assert!(pkg.getattr("__loader__")?.is_instance(&loader)?, "{module}");
                let expected_names = pkg.getattr("__all__")?.extract::<Vec<String>>()?;
                assert_eq!(
                    format!("{:x}", Sha256::digest(expected_names.join("\n").as_bytes())),
                    expected
                );
                let listed = pkg.dir()?;
                for name in expected_names {
                    assert!(listed.contains(&name)?);
                    let a = pkg.getattr(&name)?;
                    assert!(a.is(&pkg.getattr(name)?));
                }
            }
            Ok(())
        })
        .unwrap();
    }
}
#[cfg(test)]
#[test]
fn native_leaf_modules_preserve_ordered_public_exports_after_lazy_loading() {
    Python::attach(|py| -> PyResult<()> {
        let entries = py
            .import("json")?
            .call_method1(
                "loads",
                (include_str!("../tests/native/ordered-module-exports.json"),),
            )?
            .cast_into::<pyo3::types::PyDict>()?;
        for (name, names) in entries.iter() {
            let name = name.extract::<String>()?;
            let m = py.import(&name)?;
            for n in names.try_iter()? {
                m.getattr(n?.extract::<String>()?)?;
            }
            assert!(m.getattr("__all__")?.eq(names)?, "{name}");
        }
        Ok(())
    })
    .unwrap();
}
