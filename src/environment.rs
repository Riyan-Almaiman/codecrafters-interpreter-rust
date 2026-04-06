use crate::{evaluator::ValueType, expression::Statement, token::Token};

use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::Arc};

pub type EnvRef = Rc<RefCell<Environment>>;
pub enum Signal {
    None,
    Return(ValueType),
    Break,
    Continue,
}

#[derive(Debug)]
pub struct Environment {
    pub values: HashMap<String, ValueType>,
    pub outer: Option<EnvRef>,

}
impl Environment {
    pub fn new(outer: Option<EnvRef>) -> Self {
        Self {
            values: HashMap::new(),
            outer,
        }
    }
pub fn previous(env: EnvRef, distance: usize) -> EnvRef {
    let mut current = env;
    for _ in 0..distance {
        let outer = current.borrow().outer.clone().unwrap();
        current = outer;
    }
    current
}

pub fn get_at(env: EnvRef, distance: usize, name: &str) -> Option<ValueType> {
    let target = Self::previous(env, distance);
    target.borrow().values.get(name).cloned()
}
    pub fn get(&self, name: &str) -> Option<ValueType> {
        if let Some(v) = self.values.get(name) {
            return Some(v.clone());
        }

        if let Some(outer) = &self.outer {
            return outer.borrow().get(name);
        }

        None
    }

    pub fn assign(&mut self, name: &str, value: ValueType) -> bool {
        if self.values.contains_key(name) {
            self.values.insert(name.to_string(), value);
            return true;
        }

        if let Some(outer) = &self.outer {
            return outer.borrow_mut().assign(name, value);
        }

        false
    }
}
