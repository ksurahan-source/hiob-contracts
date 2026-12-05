use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyTuple};

pub fn frozen_classes(m: &Bound<'_, PyModule>, schema: &str) -> PyResult<()> {
    let py = m.py();
    let dc = py.import("dataclasses")?;
    let builtins = py.import("builtins")?;
    let specs = py
        .import("json")?
        .call_method1("loads", (schema,))?
        .cast_into::<PyDict>()?;
    for (name, spec) in specs.iter() {
        let fields = PyList::empty(py);
        for field in spec.get_item("fields")?.try_iter()? {
            let field = field?;
            let n = field.get_item(0)?;
            let ty = field.get_item(1)?;
            if field.len()? == 2 {
                fields.append((n, ty))?;
                continue;
            }
            let default = field.get_item(2)?;
            if let Ok(d) = default.cast::<PyDict>() {
                let kw = PyDict::new(py);
                let factory = d
                    .get_item("factory")?
                    .expect("class schema factory")
                    .extract::<String>()?;
                let ctor = match m.dict().get_item(&factory)? {
                    Some(ctor) => ctor,
                    None => builtins.getattr(factory)?,
                };
                kw.set_item("default_factory", ctor)?;
                fields.append((n, ty, dc.call_method("field", (), Some(&kw))?))?;
            } else if default.is_instance_of::<PyList>() {
                fields.append((n, ty, py.get_type::<PyTuple>().call1((default,))?))?;
            } else {
                fields.append((n, ty, default))?;
            }
        }
        let kw = PyDict::new(py);
        kw.set_item(
            "frozen",
            spec.cast::<PyDict>()?
                .get_item("frozen")?
                .map(|v| v.is_truthy())
                .transpose()?
                .unwrap_or(true),
        )?;
        if let Some(hook) = spec.cast::<PyDict>()?.get_item("post_init")? {
            let ns = PyDict::new(py);
            ns.set_item("__post_init__", m.getattr(hook.extract::<String>()?)?)?;
            kw.set_item("namespace", ns)?;
        }
        let c = dc.call_method("make_dataclass", (&name, fields), Some(&kw))?;
        c.setattr("__module__", m.name()?)?;
        let doc = spec.get_item("doc")?;
        if !doc.is_none() {
            c.setattr("__doc__", doc)?;
        }
        m.add(name.cast_into::<pyo3::types::PyString>()?, c)?;
    }
    Ok(())
}

pub fn literal<'py>(py: Python<'py>, values: &[&str]) -> PyResult<Bound<'py, PyAny>> {
    py.import("typing")?
        .getattr("Literal")?
        .get_item(PyTuple::new(py, values)?)
}

#[pyclass(dict)]
struct ContractMethod {
    function: Py<PyAny>,
    receiver_name: String,
}

#[pymethods]
impl ContractMethod {
    #[pyo3(signature=(*args, **kwargs))]
    fn __call__<'py>(
        &self,
        py: Python<'py>,
        args: &Bound<'py, PyTuple>,
        kwargs: Option<&Bound<'py, PyDict>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        if let Some(kw) = kwargs {
            if let Some(receiver) = kw.get_item("self")? {
                let renamed = kw.copy()?;
                renamed.del_item("self")?;
                renamed.set_item(&self.receiver_name, receiver)?;
                return self.function.bind(py).call(args, Some(&renamed));
            }
        }
        self.function.bind(py).call(args, kwargs)
    }

    fn __get__<'py>(
        slf: Bound<'py, Self>,
        obj: Option<&Bound<'py, PyAny>>,
        _owner: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        match obj {
            Some(instance) => slf
                .py()
                .import("types")?
                .call_method1("MethodType", (slf, instance)),
            None => Ok(slf.into_any()),
        }
    }
}

pub fn instance_method<'py>(
    m: &Bound<'py, PyModule>,
    owner: &str,
    name: &str,
    function: Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let py = m.py();
    let spec = py
        .import("json")?
        .call_method1("loads", (include_str!("schema/execution_api.json"),))?
        .get_item(owner)?
        .get_item("methods")?
        .get_item(name)?;
    let annotations = spec.get_item("annotations")?.cast_into::<PyDict>()?;
    let inspect = py.import("inspect")?;
    let signature = inspect.call_method1("signature", (&function,))?;
    let params = PyList::empty(py);
    let mut receiver = String::new();
    for entry in signature
        .getattr("parameters")?
        .call_method0("values")?
        .try_iter()?
    {
        let param = entry?;
        let n = param.getattr("name")?.extract::<String>()?;
        let attrs = PyDict::new(py);
        if params.is_empty() {
            receiver = n.clone();
            attrs.set_item(
                "name",
                spec.cast::<PyDict>()?
                    .get_item("receiver")?
                    .map(|v| v.extract::<String>())
                    .transpose()?
                    .unwrap_or_else(|| "self".into()),
            )?;
        }
        if let Some(annotation) = annotations.get_item(&n)? {
            attrs.set_item("annotation", annotation)?;
        }
        params.append(param.call_method("replace", (), Some(&attrs))?)?;
    }
    let attrs = PyDict::new(py);
    attrs.set_item("parameters", params)?;
    if let Some(annotation) = annotations.get_item("return")? {
        attrs.set_item("return_annotation", annotation)?;
    }
    let method = Bound::new(
        py,
        ContractMethod {
            function: function.unbind(),
            receiver_name: receiver,
        },
    )?
    .into_any();
    method.setattr(
        "__signature__",
        signature.call_method("replace", (), Some(&attrs))?,
    )?;
    method.setattr("__annotations__", annotations)?;
    method.setattr("__globals__", m.dict())?;
    method.setattr("__doc__", spec.get_item("doc")?)?;
    method.setattr("__module__", m.name()?)?;
    method.setattr("__qualname__", format!("{owner}.{name}"))?;
    method.setattr("__name__", name)?;
    Ok(method)
}

pub fn namespaces<'py>(
    module: &Bound<'py, PyModule>,
    name: &str,
    base: &Bound<'py, PyAny>,
    ns: &Bound<'py, PyDict>,
) -> PyResult<Bound<'py, PyAny>> {
    ns.set_item("__module__", module.name()?)?;
    let c = module
        .py()
        .import("builtins")?
        .call_method1("type", (name, (base,), ns))?;
    let metadata = module
        .py()
        .import("json")?
        .call_method1("loads", (include_str!("schema/execution_api.json"),))?;
    c.setattr("__doc__", metadata.get_item(name)?.get_item("doc")?)?;
    module.add(name, &c)?;
    Ok(c)
}
