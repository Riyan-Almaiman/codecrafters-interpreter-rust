use crate::{evaluator::{Callable, ValueType}, program::Program, token::NumberType};

#[derive(Debug, Clone)]
pub struct Clock;
impl Callable for Clock {
    fn arg_count(&self) -> usize {
        0
    }
    fn format_name(&self) -> String {
        "<clock>".to_string()
    }
    fn name(&self) -> String {
        "native function".to_string()
    }
    fn call(&self, _program: &mut Program, _args: Vec<ValueType>) -> Result<ValueType, ValueType> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs_f64();
        Ok(ValueType::Number(NumberType::Float(now)))
    }
}