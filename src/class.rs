use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::Arc};

use crate::{environment::Environment, evaluator::{Callable, ValueType}, function::{Function, FunctionType}, program::Program};


#[derive(Debug, Clone)]
pub struct Class {
    pub name: String,
    pub methods: HashMap<String, Function>,
    pub inherits: Option<Box<Class>>,
}
impl Class {
    pub fn find_method(&self, name: &str) -> Option<Function> {
        if let Some(method) = self.methods.get(name) {
            return Some(method.clone());
        }

        if let Some(inherits) = &self.inherits {
            return inherits.find_method(name);
        }

        None
    }
}
impl Callable for Class {
    fn arg_count(&self) -> usize {
        if let Some(initializer) = self.find_method("init") {
            initializer.arg_count()
        } else {
            0
        }
    }
    fn get_class(&self) -> Option<Arc<Class>> {
        Some(Arc::new(self.clone()))
    }

    fn name(&self) -> String {
        self.name.clone()
    }

    fn call(&self, program: &mut Program, args: Vec<ValueType>) -> Result<ValueType, ValueType> {
        let instance = ValueType::Instance {
            values: Rc::new(RefCell::new(HashMap::new())),
            class: Arc::new(self.clone()),
        };
        if let Some(initializer) = self.find_method("init") {
            let env = Rc::new(RefCell::new(Environment::new(Some(Rc::clone(
                &initializer.closure,
            )), Some(FunctionType::Initializer (initializer.name.clone())))));

            env.borrow_mut().values.insert(
                "this".to_string(),
                instance.clone(), 
            );

            let bound_init = Function {
                function_type: initializer.function_type.clone(),
                name: initializer.name.clone(),
                params: initializer.params.clone(),
                body: initializer.body.clone(),
                closure: env,
            };

            bound_init.call(program, args)?;
        }

        Ok(instance)
    }

    fn format_name(&self) -> String {
        self.name.clone()
    }
}