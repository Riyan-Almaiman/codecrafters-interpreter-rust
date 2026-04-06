use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::Arc};

use crate::{evaluator::{Callable, ValueType}, function::Function, program::Program};


#[derive(Debug, Clone)]
pub struct Class {
    pub name: String,
    pub methods: HashMap<String, Function>,
}
impl Callable for Class {
    fn arg_count(&self) -> usize {
        0
    }

    fn name(&self) -> String {
        self.name.clone()
    }

    fn call(&self, _program: &mut Program, _args: Vec<ValueType>) -> Result<ValueType, ValueType> {
        
        Ok(ValueType::Instance {
            values: Rc::new(RefCell::new(HashMap::new())),
            class: Arc::new(self.clone()),
        })
    }
    fn format_name(&self) -> String {
        format!("<{}>", self.name)
    }

}